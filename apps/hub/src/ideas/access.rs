//! Who may do what in the content garden (`docs/architecture/ideas-content-garden.md`).
//!
//! Ideas follow Social's ownership rules: an idea is shared with its workspace or private to its
//! author, and another author's private idea answers 404 for everyone, owners included. Groups and
//! tags belong to the workspace: anyone may add or rename one, and only whoever added it or an
//! owner may delete it.

use crate::{
    publishing::access::{Decision, Row, Visibility},
    workspaces::{
        Role,
        access::{self, Lock},
    },
};
use laravel::db::Transaction;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    /// Read the board or an idea on it.
    View,
    /// Write an idea, move it, or tag it.
    EditIdea,
    DeleteIdea,
    /// Add or rename a group or a tag.
    EditBoard,
    /// Delete a group or a tag.
    DeleteBoardItem,
}

pub(crate) fn decide(actor: uuid::Uuid, role: Role, action: Action, row: Option<Row>) -> Decision {
    let own = row.is_none_or(|row| row.author == actor);
    if !own && row.is_some_and(|row| row.visibility == Visibility::Private) {
        return Decision::Hidden;
    }
    let allowed = match action {
        Action::View | Action::EditIdea | Action::EditBoard => true,
        Action::DeleteIdea | Action::DeleteBoardItem => own || role == Role::Owner,
    };
    if allowed { Decision::Allow } else { Decision::Forbidden }
}

/// A member's permission in one workspace, read under the lock the caller asked for.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Access {
    pub actor: uuid::Uuid,
    role: Role,
}

impl Access {
    pub(crate) fn allows(self, action: Action, row: Row) -> bool {
        decide(self.actor, self.role, action, Some(row)) == Decision::Allow
    }

    /// Allows `action` on `row`, answering 404 or 403 otherwise.
    pub(crate) fn row(self, action: Action, row: Row) -> laravel::Result<()> {
        match decide(self.actor, self.role, action, Some(row)) {
            Decision::Allow => Ok(()),
            Decision::Forbidden => Err(laravel::abort(403)),
            Decision::Hidden => Err(laravel::abort(404)),
        }
    }

    /// A workspace-owned row: a group or a tag. One whose author's account is gone is an owner's.
    pub(crate) fn shared(author: Option<uuid::Uuid>) -> Row {
        Row {
            author: author.unwrap_or_default(),
            visibility: Visibility::Workspace,
        }
    }
}

/// The caller's access to a live workspace they belong to; 404 otherwise. Writes pass
/// [`Lock::Exclusive`]: Social's writes and transfers take the same workspace lock first, so a
/// transfer never races an edit of the ideas it moves.
pub(crate) async fn authorize(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    actor: uuid::Uuid,
    lock: Lock,
) -> laravel::Result<Access> {
    let role = access::role(tx, workspace, actor, lock).await?;
    Ok(Access { actor, role })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: uuid::Uuid = uuid::Uuid::from_u128(1);
    const OTHER: uuid::Uuid = uuid::Uuid::from_u128(2);

    fn row(author: uuid::Uuid, visibility: Visibility) -> Option<Row> {
        Some(Row { author, visibility })
    }

    #[test]
    fn another_authors_private_idea_is_hidden_even_from_owners() {
        for action in [Action::View, Action::EditIdea, Action::DeleteIdea] {
            assert_eq!(
                decide(ME, Role::Owner, action, row(OTHER, Visibility::Private)),
                Decision::Hidden
            );
        }
    }

    #[test]
    fn members_edit_shared_ideas_but_delete_only_their_own() {
        let shared = row(OTHER, Visibility::Workspace);
        assert_eq!(decide(ME, Role::Member, Action::EditIdea, shared), Decision::Allow);
        assert_eq!(
            decide(ME, Role::Member, Action::DeleteIdea, shared),
            Decision::Forbidden
        );
        assert_eq!(decide(ME, Role::Owner, Action::DeleteIdea, shared), Decision::Allow);
        assert_eq!(
            decide(ME, Role::Member, Action::DeleteIdea, row(ME, Visibility::Private)),
            Decision::Allow
        );
    }

    #[test]
    fn board_items_are_deleted_by_their_author_or_an_owner() {
        let group = Some(Access::shared(Some(OTHER)));
        assert_eq!(decide(ME, Role::Member, Action::EditBoard, group), Decision::Allow);
        assert_eq!(
            decide(ME, Role::Member, Action::DeleteBoardItem, group),
            Decision::Forbidden
        );
        assert_eq!(decide(ME, Role::Owner, Action::DeleteBoardItem, group), Decision::Allow);
        let orphan = Some(Access::shared(None));
        assert_eq!(
            decide(ME, Role::Member, Action::DeleteBoardItem, orphan),
            Decision::Forbidden
        );
    }
}
