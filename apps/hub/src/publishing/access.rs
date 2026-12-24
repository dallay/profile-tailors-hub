//! The one place Social decides who may do what (`docs/architecture/social-ownership-and-accounts.md`).
//!
//! A row is either shared with its workspace or private to its author. A private row of another
//! author answers 404 for everyone, owners included, so ids cannot be probed; a shared row the
//! caller may see but not change answers 403. New actions must be decided in [`decide`]: it lists
//! every action, so the compiler rejects one nobody decided.

use super::application::Author;
use crate::workspaces::domain::Role;
use laravel::db::{self, Transaction};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    /// Read the posts page, the dashboard overview or the media list, or a post on them.
    View,
    /// Create or edit a post or idea.
    EditPost,
    DeletePost,
    /// Schedule, queue or publish a post through the caller's own connection.
    PublishPost,
    CancelPost,
    EditSchedule,
    Connect,
    Disconnect,
    UploadMedia,
    /// Read an image, attach it to a post, or serve it to a provider through a signed link.
    ReadMedia,
    DeleteMedia,
    /// The worker claiming a due publication to send it on its author's behalf.
    Deliver,
    /// Move the caller's own private posts, ideas and images to the workspace, or ask to.
    RequestTransfer,
    /// Approve or reject a member's request to move their rows.
    DecideTransfer,
    /// Make the rows of an applied transfer private again, where nobody changed them since.
    UndoTransfer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Visibility {
    Private,
    Workspace,
}

impl Visibility {
    /// What the database stores; anything unknown is treated as private.
    pub(crate) fn stored(value: &str) -> Self {
        if value == "workspace" {
            Self::Workspace
        } else {
            Self::Private
        }
    }
}

/// The row an action touches: who wrote it and who may see it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Row {
    pub author: uuid::Uuid,
    pub visibility: Visibility,
}

impl Row {
    pub(crate) fn stored(author: uuid::Uuid, visibility: &str) -> Self {
        Self {
            author,
            visibility: Visibility::stored(visibility),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Decision {
    Allow,
    /// Visible to the caller, who may not do this to it: 403.
    Forbidden,
    /// Out of the caller's reach: 404.
    Hidden,
}

/// The decision for a member of the workspace, or for nobody (`role: None`). Without a row the
/// action is a workspace-level one, such as listing or creating.
pub(crate) fn decide(actor: uuid::Uuid, role: Option<Role>, action: Action, row: Option<Row>) -> Decision {
    let Some(role) = role else { return Decision::Hidden };
    let own = row.is_none_or(|row| row.author == actor);
    if !own && row.is_some_and(|row| row.visibility == Visibility::Private) {
        return Decision::Hidden;
    }
    let owner = role == Role::Owner;
    let allowed = match action {
        Action::View | Action::EditPost | Action::ReadMedia => true,
        Action::DeletePost | Action::CancelPost | Action::DeleteMedia => own || owner,
        // A post is delivered through its author's own connection until channel accounts land.
        Action::PublishPost
        | Action::Deliver
        | Action::EditSchedule
        | Action::Connect
        | Action::Disconnect
        | Action::UploadMedia => own,
        // Only the author consents to moving their rows; an owner approves, and may undo it.
        Action::RequestTransfer => own,
        Action::DecideTransfer | Action::UndoTransfer => owner,
    };
    if allowed { Decision::Allow } else { Decision::Forbidden }
}

/// A workspace-level permission, granted only by [`authorize`] or [`lookup`]. Row checks go
/// through it so they reuse the role read under the same lock.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Access {
    actor: uuid::Uuid,
    role: Role,
}

impl Access {
    pub(crate) fn decide(self, action: Action, row: Row) -> Decision {
        decide(self.actor, Some(self.role), action, Some(row))
    }

    pub(crate) fn allows(self, action: Action, row: Row) -> bool {
        self.decide(action, row) == Decision::Allow
    }

    pub(crate) fn is_owner(self) -> bool {
        self.role == Role::Owner
    }

    /// A transfer request is seen by its author and by owners; anyone else gets 404.
    pub(crate) fn sees_request(self, author: uuid::Uuid) -> bool {
        self.is_owner() || author == self.actor
    }

    /// Allows `action` on `row`, answering 404 or 403 otherwise.
    pub(crate) fn row(self, action: Action, row: Row) -> laravel::Result<()> {
        match self.decide(action, row) {
            Decision::Allow => Ok(()),
            Decision::Forbidden => Err(laravel::abort(403)),
            Decision::Hidden => Err(laravel::abort(404)),
        }
    }
}

/// Locks the workspace and the actor's membership, and returns the permission when `action` is
/// allowed there. Archived workspaces and non-members get `None`.
pub(crate) async fn lookup(tx: &mut Transaction<'_>, actor: Author, action: Action) -> laravel::Result<Option<Access>> {
    // Workspace mutations take the same locks first, so a check cannot straddle a membership
    // removal, an archive or a deletion.
    let role = tx
        .query(
            "SELECT m.role FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id
             WHERE w.id=$1 AND m.user_id=$2 AND w.archived_at IS NULL FOR UPDATE OF w,m",
        )
        .bind(actor.workspace)
        .bind(actor.user)
        .scalar::<String>()
        .await?;
    let role = match role.as_deref() {
        Some("owner") => Some(Role::Owner),
        Some("member") => Some(Role::Member),
        _ => None,
    };
    Ok(role
        .filter(|role| decide(actor.user, Some(*role), action, None) == Decision::Allow)
        .map(|role| Access {
            actor: actor.user,
            role,
        }))
}

/// The fresh check for a delivery step that runs after the claim committed: the author may
/// still deliver here, and the account the claim used (`subject`) is still connected. `Err`
/// carries the error code to store; nothing has been sent at that point.
pub(crate) async fn recheck_delivery(actor: Author, subject: String) -> Result<(), &'static str> {
    let checked = db::transaction(async move |tx| {
        if lookup(tx, actor, Action::Deliver).await?.is_none() {
            return Ok(Err("access_revoked"));
        }
        let connected = tx
            .query(
                "SELECT EXISTS(SELECT FROM social_connections WHERE workspace_id=$1 AND user_id=$2
                 AND network=$3 AND subject=$4 AND expires_at>$5)",
            )
            .bind(actor.workspace)
            .bind(actor.user)
            .bind(actor.network())
            .bind(subject)
            .bind(super::now())
            .scalar::<bool>()
            .await?;
        Ok(if connected == Some(true) {
            Ok(())
        } else {
            Err("reconnect")
        })
    })
    .await;
    // A check that could not run is not a revocation, but it still must not let the post out.
    checked.unwrap_or(Err("access_check"))
}

/// Whether a throttled delivery may go back on the schedule: its author is still a member of a
/// live workspace. It takes the workspace and membership locks first, as a removal does. `Err`
/// carries the error code to store on the cancelled delivery.
pub(crate) async fn may_retry(tx: &mut Transaction<'_>, actor: Author) -> laravel::Result<Result<(), &'static str>> {
    if lookup(tx, actor, Action::Deliver).await?.is_some() {
        return Ok(Ok(()));
    }
    Ok(Err(if is_member(tx, actor.workspace, actor.user).await? {
        "access_revoked"
    } else {
        "author_left"
    }))
}

/// Whether `user` is still a member of `workspace`. Call it after [`lookup`] or [`authorize`],
/// so it reads under the workspace lock a removal also takes.
pub(crate) async fn is_member(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    user: uuid::Uuid,
) -> laravel::Result<bool> {
    let member = tx
        .query("SELECT EXISTS(SELECT FROM workspace_memberships WHERE workspace_id=$1 AND user_id=$2)")
        .bind(workspace)
        .bind(user)
        .scalar::<bool>()
        .await?;
    Ok(member == Some(true))
}

/// Like [`lookup`], answering 404 when the action is not allowed.
pub(crate) async fn authorize(tx: &mut Transaction<'_>, actor: Author, action: Action) -> laravel::Result<Access> {
    lookup(tx, actor, action).await?.ok_or_else(|| laravel::abort(404))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACTIONS: [Action; 15] = [
        Action::View,
        Action::EditPost,
        Action::DeletePost,
        Action::PublishPost,
        Action::CancelPost,
        Action::EditSchedule,
        Action::Connect,
        Action::Disconnect,
        Action::UploadMedia,
        Action::ReadMedia,
        Action::DeleteMedia,
        Action::Deliver,
        Action::RequestTransfer,
        Action::DecideTransfer,
        Action::UndoTransfer,
    ];
    /// What only an owner may do, even on the member's own rows.
    const OWNER_ONLY: [Action; 2] = [Action::DecideTransfer, Action::UndoTransfer];
    const ACTOR: uuid::Uuid = uuid::Uuid::from_u128(1);
    const OTHER: uuid::Uuid = uuid::Uuid::from_u128(2);

    fn row(author: uuid::Uuid, visibility: Visibility) -> Option<Row> {
        Some(Row { author, visibility })
    }

    #[test]
    fn members_act_on_their_own_rows_and_non_members_act_on_none() {
        for action in ACTIONS {
            for role in [Role::Owner, Role::Member] {
                let expected = if role == Role::Member && OWNER_ONLY.contains(&action) {
                    Decision::Forbidden
                } else {
                    Decision::Allow
                };
                assert_eq!(decide(ACTOR, Some(role), action, None), expected, "{role:?} {action:?}");
                for visibility in [Visibility::Private, Visibility::Workspace] {
                    assert_eq!(
                        decide(ACTOR, Some(role), action, row(ACTOR, visibility)),
                        expected,
                        "{role:?} {action:?} own {visibility:?} row"
                    );
                }
            }
            assert_eq!(
                decide(ACTOR, None, action, None),
                Decision::Hidden,
                "non-member {action:?}"
            );
            for visibility in [Visibility::Private, Visibility::Workspace] {
                assert_eq!(decide(ACTOR, None, action, row(ACTOR, visibility)), Decision::Hidden);
                assert_eq!(decide(ACTOR, None, action, row(OTHER, visibility)), Decision::Hidden);
            }
        }
    }

    #[test]
    fn another_authors_private_row_is_out_of_reach_for_owners_too() {
        for action in ACTIONS {
            for role in [Role::Owner, Role::Member] {
                assert_eq!(
                    decide(ACTOR, Some(role), action, row(OTHER, Visibility::Private)),
                    Decision::Hidden,
                    "{role:?} {action:?}"
                );
                let access = Access { actor: ACTOR, role };
                let error = access
                    .row(
                        action,
                        Row {
                            author: OTHER,
                            visibility: Visibility::Private,
                        },
                    )
                    .expect_err("hidden");
                assert_eq!(error.status().as_u16(), 404, "{role:?} {action:?}");
            }
        }
    }

    #[test]
    fn another_authors_shared_row_follows_the_matrix() {
        use Decision::{Allow, Forbidden};
        let expected = |action: Action| match action {
            Action::View | Action::EditPost | Action::ReadMedia => (Allow, Allow),
            Action::DeletePost
            | Action::CancelPost
            | Action::DeleteMedia
            | Action::DecideTransfer
            | Action::UndoTransfer => (Allow, Forbidden),
            Action::RequestTransfer
            | Action::PublishPost
            | Action::Deliver
            | Action::EditSchedule
            | Action::Connect
            | Action::Disconnect
            | Action::UploadMedia => (Forbidden, Forbidden),
        };
        for action in ACTIONS {
            let (owner, member) = expected(action);
            let shared = row(OTHER, Visibility::Workspace);
            assert_eq!(
                decide(ACTOR, Some(Role::Owner), action, shared),
                owner,
                "owner {action:?}"
            );
            assert_eq!(
                decide(ACTOR, Some(Role::Member), action, shared),
                member,
                "member {action:?}"
            );
        }
    }

    #[test]
    fn unknown_stored_visibility_is_private() {
        assert_eq!(Visibility::stored("workspace"), Visibility::Workspace);
        assert_eq!(Visibility::stored("private"), Visibility::Private);
        assert_eq!(Visibility::stored("public"), Visibility::Private);
    }
}
