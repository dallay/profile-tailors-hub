//! The one place Social decides who may do what (step 1 of
//! `docs/architecture/social-ownership-and-accounts.md`).
//!
//! Until the visibility steps land, every Social row is private to its author, owners included,
//! and anything outside that answers 404 so ids cannot be probed. New actions must be decided in
//! [`allows`]: it lists every action, so the compiler rejects one nobody decided.

use super::application::Author;
use crate::workspaces::domain::Role;
use laravel::db::{self, Transaction};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    /// Read the posts page, the dashboard overview or the media list.
    View,
    /// Create, edit, schedule, queue, publish, cancel or delete a post or idea.
    EditPost,
    EditSchedule,
    Connect,
    Disconnect,
    UploadMedia,
    /// Read an image, attach it to a post, or serve it to a provider through a signed link.
    ReadMedia,
    DeleteMedia,
    /// The worker claiming a due publication to send it on its author's behalf.
    Deliver,
}

/// The decision for a member of the workspace, or for nobody (`role: None`). `row_author` is
/// the author of the row the action touches, when it touches one.
pub(crate) fn allows(actor: uuid::Uuid, role: Option<Role>, action: Action, row_author: Option<uuid::Uuid>) -> bool {
    let Some(role) = role else { return false };
    let in_workspace = match action {
        Action::View
        | Action::EditPost
        | Action::EditSchedule
        | Action::Connect
        | Action::Disconnect
        | Action::UploadMedia
        | Action::ReadMedia
        | Action::DeleteMedia
        | Action::Deliver => matches!(role, Role::Owner | Role::Member),
    };
    in_workspace && row_author.is_none_or(|author| author == actor)
}

/// A workspace-level permission, granted only by [`authorize`] or [`lookup`]. Row checks go
/// through it so they reuse the role read under the same lock.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Access {
    actor: uuid::Uuid,
    role: Role,
}

impl Access {
    /// Allows `action` on a row written by `author`; any other row answers 404.
    pub(crate) fn row(self, action: Action, author: uuid::Uuid) -> laravel::Result<()> {
        if allows(self.actor, Some(self.role), action, Some(author)) {
            Ok(())
        } else {
            Err(laravel::abort(404))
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
        .filter(|role| allows(actor.user, Some(*role), action, None))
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

/// Like [`lookup`], answering 404 when the action is not allowed.
pub(crate) async fn authorize(tx: &mut Transaction<'_>, actor: Author, action: Action) -> laravel::Result<Access> {
    lookup(tx, actor, action).await?.ok_or_else(|| laravel::abort(404))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACTIONS: [Action; 9] = [
        Action::View,
        Action::EditPost,
        Action::EditSchedule,
        Action::Connect,
        Action::Disconnect,
        Action::UploadMedia,
        Action::ReadMedia,
        Action::DeleteMedia,
        Action::Deliver,
    ];

    #[test]
    fn members_and_owners_act_on_their_own_rows_and_nobody_else_acts_at_all() {
        let actor = uuid::Uuid::from_u128(1);
        for action in ACTIONS {
            for role in [Role::Owner, Role::Member] {
                assert!(allows(actor, Some(role), action, None), "{role:?} {action:?}");
                assert!(
                    allows(actor, Some(role), action, Some(actor)),
                    "{role:?} {action:?} own row"
                );
            }
            assert!(!allows(actor, None, action, None), "non-member {action:?}");
            assert!(
                !allows(actor, None, action, Some(actor)),
                "non-member {action:?} own row"
            );
        }
    }

    #[test]
    fn another_authors_row_is_out_of_reach_for_owners_too() {
        let actor = uuid::Uuid::from_u128(1);
        let author = uuid::Uuid::from_u128(2);
        for action in ACTIONS {
            for role in [Role::Owner, Role::Member] {
                assert!(!allows(actor, Some(role), action, Some(author)), "{role:?} {action:?}");
                let access = Access { actor, role };
                assert!(access.row(action, author).is_err(), "{role:?} {action:?}");
                assert!(access.row(action, actor).is_ok(), "{role:?} {action:?}");
            }
        }
    }
}
