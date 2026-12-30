//! Workspace archival and membership authorization queries shared across feature domains.

use laravel::db::Transaction;

use crate::workspaces::Role;

/// Row-locking behavior for workspace membership queries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lock {
    /// Reads workspace archival and membership state without taking row locks.
    Unlocked,
    /// Locks the workspace and membership rows (`FOR SHARE OF w,m`) for the transaction,
    /// allowing concurrent readers while workspace mutations (`FOR UPDATE`) wait.
    Shared,
    /// Locks the workspace and membership rows (`FOR UPDATE OF w,m`) for the transaction.
    Exclusive,
}

async fn query_role(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    lock: Lock,
) -> laravel::Result<String> {
    let sql = match lock {
        Lock::Unlocked => {
            "SELECT m.role FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id \
             WHERE w.id=$1 AND w.archived_at IS NULL AND m.user_id=$2"
        }
        Lock::Shared => {
            "SELECT m.role FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id \
             WHERE w.id=$1 AND w.archived_at IS NULL AND m.user_id=$2 FOR SHARE OF w,m"
        }
        Lock::Exclusive => {
            "SELECT m.role FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id \
             WHERE w.id=$1 AND w.archived_at IS NULL AND m.user_id=$2 FOR UPDATE OF w,m"
        }
    };
    tx.query(sql)
        .bind(workspace)
        .bind(user)
        .scalar::<String>()
        .await?
        .ok_or_else(|| laravel::abort(404))
}

fn parse_role(role: &str) -> laravel::Result<Role> {
    match role {
        "owner" => Ok(Role::Owner),
        "member" => Ok(Role::Member),
        _ => Err(laravel::abort(500)),
    }
}

/// Resolves the actor's role in an unarchived workspace.
///
/// Returns HTTP 404 when the workspace is missing, archived, or lacks membership for `user`,
/// and HTTP 500 if a stored role value is unrecognized.
pub(crate) async fn role(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    lock: Lock,
) -> laravel::Result<Role> {
    let raw = query_role(tx, workspace, user, lock).await?;
    parse_role(&raw)
}

/// Requires owner access on an unarchived workspace.
///
/// Returns HTTP 404 when the workspace is missing, archived, or lacks membership for `user`,
/// and HTTP 403 when the member is not an owner.
pub(crate) async fn require_owner(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    lock: Lock,
) -> laravel::Result<()> {
    if query_role(tx, workspace, user, lock).await? != "owner" {
        return Err(laravel::abort(403));
    }
    Ok(())
}

/// Returns whether the actor is an owner of an unarchived workspace.
///
/// Returns HTTP 404 when the workspace is missing, archived, or lacks membership for `user`.
pub(crate) async fn is_owner(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    lock: Lock,
) -> laravel::Result<bool> {
    Ok(query_role(tx, workspace, user, lock).await? == "owner")
}

#[cfg(test)]
mod tests {
    use super::*;
    use laravel::{db, testing::prelude::*};
    use tokio_postgres::{Client, NoTls, error::SqlState};

    #[test]
    fn parse_role_maps_known_roles_and_aborts_500_on_unknown() {
        assert_eq!(parse_role("owner").expect("owner role"), Role::Owner);
        assert_eq!(parse_role("member").expect("member role"), Role::Member);
        let error = parse_role("guest").expect_err("unknown role should fail");
        assert_eq!(error.status().as_u16(), 500);
    }

    const FIXTURE: &str = "
    WITH people AS (
        INSERT INTO users(name,email,password) VALUES
            ('Access owner','ws-access-owner@example.test','unused'),
            ('Access member','ws-access-member@example.test','unused'),
            ('Access outsider','ws-access-outsider@example.test','unused') RETURNING id,email
    ), spaces AS (
        INSERT INTO workspaces(name,archived_at) VALUES
            ('Workspace access active',NULL),
            ('Workspace access archived',1) RETURNING id,name
    ), memberships AS (
        INSERT INTO workspace_memberships(workspace_id,user_id,role)
        SELECT spaces.id,people.id,CASE WHEN email='ws-access-member@example.test' THEN 'member' ELSE 'owner' END
        FROM spaces CROSS JOIN people
        WHERE email<>'ws-access-outsider@example.test'
    ) SELECT
        (SELECT id::text FROM spaces WHERE name='Workspace access active'),
        (SELECT id::text FROM spaces WHERE name='Workspace access archived'),
        (SELECT id::text FROM people WHERE email='ws-access-owner@example.test'),
        (SELECT id::text FROM people WHERE email='ws-access-member@example.test'),
        (SELECT id::text FROM people WHERE email='ws-access-outsider@example.test')";

    const CLEANUP: &str = "DELETE FROM workspaces WHERE name IN ('Workspace access active','Workspace access archived');
    DELETE FROM users WHERE email IN ('ws-access-owner@example.test','ws-access-member@example.test','ws-access-outsider@example.test')";

    fn failure(error: impl std::fmt::Display) -> laravel::Error {
        laravel::Error::msg(error.to_string())
    }

    async fn session(app: &Application) -> laravel::Result<Client> {
        let name = db::query!("SELECT current_database()")
            .scalar::<String>()
            .await?
            .expect("test database");
        let urls = app.config().section::<crate::config::services::TestDatabaseUrls>();
        let mut url = url::Url::parse(urls.database_url.as_ref().expect("test database URL")).map_err(failure)?;
        url.set_path(&format!("/{name}"));
        let (client, connection) = tokio_postgres::connect(url.as_str(), NoTls).await.map_err(failure)?;
        tokio::spawn(async move {
            let _ = connection.await;
        });
        Ok(client)
    }

    fn expect_status<T>(result: laravel::Result<T>, expected: u16) -> laravel::Result<()> {
        match result {
            Err(error) if error.status().as_u16() == expected => Ok(()),
            Err(error) => Err(laravel::Error::msg(format!(
                "expected status {expected}, got {} ({error})",
                error.status().as_u16()
            ))),
            Ok(_) => Err(laravel::Error::msg(format!("expected status {expected}, got Ok"))),
        }
    }

    async fn expect_locked(client: &Client, sql: &str) -> laravel::Result<()> {
        match client.batch_execute(sql).await {
            Err(error) if error.code() == Some(&SqlState::LOCK_NOT_AVAILABLE) => Ok(()),
            Err(error) => Err(failure(error)),
            Ok(()) => Err(laravel::Error::msg("expected row lock to be held")),
        }
    }

    #[laravel::test(app = crate::testing::create)]
    async fn access_enforces_membership_roles_archival_and_lock_modes(app: Application) -> laravel::Result<()> {
        let external = session(&app).await?;
        let fixture = external.query_one(FIXTURE, &[]).await.map_err(failure)?;
        let as_uuid = |index| uuid::Uuid::parse_str(&fixture.get::<_, String>(index)).expect("fixture uuid");
        let active = as_uuid(0usize);
        let archived = as_uuid(1usize);
        let owner = as_uuid(2usize);
        let member = as_uuid(3usize);
        let outsider = as_uuid(4usize);

        let run = async {
            for lock in [Lock::Unlocked, Lock::Shared, Lock::Exclusive] {
                let mut outcome = None;
                let _rollback: laravel::Result<()> = db::transaction(async |tx| {
                    outcome = Some(
                        async {
                            assert_eq!(role(tx, active, owner, lock).await?, Role::Owner);
                            assert!(is_owner(tx, active, owner, lock).await?);
                            require_owner(tx, active, owner, lock).await?;

                            assert_eq!(role(tx, active, member, lock).await?, Role::Member);
                            assert!(!is_owner(tx, active, member, lock).await?);
                            expect_status(require_owner(tx, active, member, lock).await, 403)?;

                            expect_status(role(tx, active, outsider, lock).await, 404)?;
                            expect_status(is_owner(tx, active, outsider, lock).await, 404)?;
                            expect_status(require_owner(tx, active, outsider, lock).await, 404)?;

                            expect_status(role(tx, archived, owner, lock).await, 404)?;
                            expect_status(is_owner(tx, archived, owner, lock).await, 404)?;
                            expect_status(require_owner(tx, archived, owner, lock).await, 404)?;

                            let missing = uuid::Uuid::new_v4();
                            expect_status(role(tx, missing, owner, lock).await, 404)?;
                            expect_status(require_owner(tx, missing, owner, lock).await, 404)?;
                            Ok::<(), laravel::Error>(())
                        }
                        .await,
                    );
                    Err(laravel::Error::msg("release test locks"))
                })
                .await;
                outcome.expect("transaction body should execute")?;
            }

            // Unlocked queries must not hold row locks on workspaces or workspace_memberships.
            let mut unlocked_outcome = None;
            let _rollback: laravel::Result<()> = db::transaction(async |tx| {
                unlocked_outcome = Some(
                    async {
                        assert!(is_owner(tx, active, owner, Lock::Unlocked).await?);
                        external
                            .batch_execute(
                                "SELECT id FROM workspaces WHERE name='Workspace access active' FOR UPDATE NOWAIT",
                            )
                            .await
                            .map_err(failure)?;
                        external
                            .batch_execute(
                                "SELECT m.user_id FROM workspace_memberships m JOIN users u ON u.id=m.user_id \
                                 WHERE u.email='ws-access-owner@example.test' FOR UPDATE OF m NOWAIT",
                            )
                            .await
                            .map_err(failure)?;
                        Ok::<(), laravel::Error>(())
                    }
                    .await,
                );
                Err(laravel::Error::msg("release test locks"))
            })
            .await;
            unlocked_outcome.expect("unlocked check should execute")?;

            // Shared queries must allow concurrent FOR SHARE locks while blocking FOR UPDATE locks.
            let mut shared_outcome = None;
            let _rollback: laravel::Result<()> = db::transaction(async |tx| {
                shared_outcome = Some(
                    async {
                        assert_eq!(role(tx, active, owner, Lock::Shared).await?, Role::Owner);
                        external
                            .batch_execute(
                                "SELECT id FROM workspaces WHERE name='Workspace access active' FOR SHARE NOWAIT",
                            )
                            .await
                            .map_err(failure)?;
                        external
                            .batch_execute(
                                "SELECT m.user_id FROM workspace_memberships m JOIN users u ON u.id=m.user_id \
                                 WHERE u.email='ws-access-owner@example.test' FOR SHARE OF m NOWAIT",
                            )
                            .await
                            .map_err(failure)?;
                        expect_locked(
                            &external,
                            "SELECT id FROM workspaces WHERE name='Workspace access active' FOR UPDATE NOWAIT",
                        )
                        .await?;
                        expect_locked(
                            &external,
                            "SELECT m.user_id FROM workspace_memberships m JOIN users u ON u.id=m.user_id \
                             WHERE u.email='ws-access-owner@example.test' FOR UPDATE OF m NOWAIT",
                        )
                        .await?;
                        Ok::<(), laravel::Error>(())
                    }
                    .await,
                );
                Err(laravel::Error::msg("release test locks"))
            })
            .await;
            shared_outcome.expect("shared check should execute")?;

            // Exclusive queries must hold FOR UPDATE OF w,m locks until transaction end.
            let mut locked_outcome = None;
            let _rollback: laravel::Result<()> = db::transaction(async |tx| {
                locked_outcome = Some(
                    async {
                        require_owner(tx, active, owner, Lock::Exclusive).await?;
                        expect_locked(
                            &external,
                            "SELECT id FROM workspaces WHERE name='Workspace access active' FOR UPDATE NOWAIT",
                        )
                        .await?;
                        expect_locked(
                            &external,
                            "SELECT m.user_id FROM workspace_memberships m JOIN users u ON u.id=m.user_id \
                             WHERE u.email='ws-access-owner@example.test' FOR UPDATE OF m NOWAIT",
                        )
                        .await?;
                        Ok::<(), laravel::Error>(())
                    }
                    .await,
                );
                Err(laravel::Error::msg("release test locks"))
            })
            .await;
            locked_outcome.expect("locked check should execute")
        }
        .await;

        external.batch_execute(CLEANUP).await.map_err(failure)?;
        run
    }
}
