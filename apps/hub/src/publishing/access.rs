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
    /// Schedule, queue or publish a post. Which account it may go out through is decided by
    /// [`publish_through`].
    PublishPost,
    CancelPost,
    /// Edit the posting schedule of an account: the connector's for a private one, an owner's for
    /// a shared one.
    EditSchedule,
    /// Connect or reconnect one's own private account.
    Connect,
    /// Disconnect an account: its connector always may, and an owner may disconnect a shared one.
    Disconnect,
    /// Share one's own private account with the workspace: an owner's applies at once, a member's
    /// waits for an owner's approval. Only the connector consents.
    ShareAccount,
    /// Approve or reject a member's request to share their account.
    DecideAccountShare,
    /// Take back one's own waiting request to share an account.
    WithdrawAccountShare,
    /// Change who may publish through a shared account.
    UpdateAccount,
    UploadMedia,
    /// Read an image, attach it to a post, or serve it to a provider through a signed link.
    ReadMedia,
    DeleteMedia,
    /// The worker claiming a due publication to send it on its publisher's behalf.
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
    let shared = row.is_some_and(|row| row.visibility == Visibility::Workspace);
    let allowed = match action {
        // Sending is decided again per account by `publish_through`.
        Action::View | Action::EditPost | Action::ReadMedia | Action::PublishPost | Action::Deliver => true,
        Action::DeletePost | Action::CancelPost | Action::DeleteMedia => own || owner,
        // A shared account is the workspace's: its schedule and its switch are an owner's.
        Action::EditSchedule => {
            if shared {
                owner
            } else {
                own
            }
        }
        Action::UpdateAccount => owner,
        // The credential is the connector's identity, so they may always remove it.
        Action::Disconnect => own || (owner && shared),
        Action::Connect | Action::UploadMedia => own,
        Action::ShareAccount => own && !shared,
        Action::WithdrawAccountShare => own,
        // Only the author consents to moving their rows; an owner approves, and may undo it.
        Action::RequestTransfer => own,
        Action::DecideTransfer | Action::UndoTransfer | Action::DecideAccountShare => owner,
    };
    if allowed { Decision::Allow } else { Decision::Forbidden }
}

/// The account a post would go out through, as the publishing rules see it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Grant {
    pub connector: uuid::Uuid,
    pub visibility: Visibility,
    pub members_can_publish: bool,
}

impl Grant {
    pub(crate) fn row(self) -> Row {
        Row {
            author: self.connector,
            visibility: self.visibility,
        }
    }
}

/// Whether `actor` may publish through `account` at all: a private account is its connector's
/// alone; a shared one is an owner's, and a member's once an owner turns `members_can_publish` on.
pub(crate) fn may_use(actor: uuid::Uuid, role: Role, account: Grant) -> Decision {
    match account.visibility {
        Visibility::Private if account.connector == actor => Decision::Allow,
        Visibility::Private => Decision::Hidden,
        Visibility::Workspace if role == Role::Owner || account.members_can_publish => Decision::Allow,
        Visibility::Workspace => Decision::Forbidden,
    }
}

/// Whether `actor` may send `post` through `account`. A personal profile carries only what its
/// connector wrote; a teammate's shared post goes out through a shared account.
pub(crate) fn publish_through(actor: uuid::Uuid, role: Role, post: Row, account: Grant) -> Decision {
    let seen = decide(actor, Some(role), Action::PublishPost, Some(post));
    if seen != Decision::Allow {
        return seen;
    }
    match may_use(actor, role, account) {
        Decision::Allow if post.author == actor || account.visibility == Visibility::Workspace => Decision::Allow,
        Decision::Allow => Decision::Forbidden,
        refused => refused,
    }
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

    pub(crate) fn may_use(self, account: Grant) -> bool {
        may_use(self.actor, self.role, account) == Decision::Allow
    }

    /// Allows sending `post` through `account`, answering 404 or 403 otherwise.
    pub(crate) fn publish_through(self, post: Row, account: Grant) -> laravel::Result<()> {
        answer(publish_through(self.actor, self.role, post, account))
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
        answer(self.decide(action, row))
    }
}

fn answer(decision: Decision) -> laravel::Result<()> {
    match decision {
        Decision::Allow => Ok(()),
        Decision::Forbidden => Err(laravel::abort(403)),
        Decision::Hidden => Err(laravel::abort(404)),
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

/// A claimed delivery: who sends which post through which account, and the provider identity
/// the claim found on that account.
#[derive(Clone, Debug)]
pub(crate) struct Delivery {
    pub publisher: Author,
    pub post: uuid::Uuid,
    pub account: uuid::Uuid,
    pub subject: String,
}

/// Whether the publisher, whose membership `access` holds locked, may still send the post through
/// the account the claim used. `Err` carries the error code to store.
pub(crate) async fn may_deliver(
    tx: &mut Transaction<'_>,
    access: Access,
    delivery: &Delivery,
) -> laravel::Result<Result<(), &'static str>> {
    let workspace = delivery.publisher.workspace;
    let Some(account) = super::accounts::grant(tx, workspace, delivery.account, Some(&delivery.subject)).await? else {
        return Ok(Err("reconnect"));
    };
    let post = tx
        .query("SELECT created_by,visibility FROM posts WHERE id=$1 AND workspace_id=$2")
        .bind(delivery.post)
        .bind(workspace)
        .select_one()
        .await?;
    let Some(post) = post else {
        return Ok(Err("access_revoked"));
    };
    let post = Row::stored(post.try_get("created_by")?, &post.try_get::<String>("visibility")?);
    Ok(
        if publish_through(access.actor, access.role, post, account) == Decision::Allow {
            Ok(())
        } else {
            Err("access_revoked")
        },
    )
}

/// The fresh check for a delivery step that runs after the claim committed: the publisher may
/// still send this post through this account, and the account still has the identity the claim
/// used. `Err` carries the error code to store; nothing has been sent at that point.
pub(crate) async fn recheck_delivery(delivery: Delivery) -> Result<(), &'static str> {
    let checked = db::transaction(async move |tx| {
        let Some(access) = lookup(tx, delivery.publisher, Action::Deliver).await? else {
            return Ok(Err("access_revoked"));
        };
        may_deliver(tx, access, &delivery).await
    })
    .await;
    // A check that could not run is not a revocation, but it still must not let the post out.
    checked.unwrap_or(Err("access_check"))
}

/// Whether a throttled delivery may go back on the schedule: its publisher is still a member of a
/// live workspace and may still send it through the same account. It takes the workspace and
/// membership locks first, as a removal does. `Err` carries the error code to store on the
/// cancelled delivery.
pub(crate) async fn may_retry(
    tx: &mut Transaction<'_>,
    actor: Author,
    delivery: Option<&Delivery>,
) -> laravel::Result<Result<(), &'static str>> {
    if let Some(access) = lookup(tx, actor, Action::Deliver).await? {
        // A delivery without an account lost it while the request was in flight.
        return match delivery {
            Some(delivery) => may_deliver(tx, access, delivery).await,
            None => Ok(Err("reconnect")),
        };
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

    const ACTIONS: [Action; 19] = [
        Action::View,
        Action::EditPost,
        Action::DeletePost,
        Action::PublishPost,
        Action::CancelPost,
        Action::EditSchedule,
        Action::Connect,
        Action::Disconnect,
        Action::ShareAccount,
        Action::DecideAccountShare,
        Action::WithdrawAccountShare,
        Action::UpdateAccount,
        Action::UploadMedia,
        Action::ReadMedia,
        Action::DeleteMedia,
        Action::Deliver,
        Action::RequestTransfer,
        Action::DecideTransfer,
        Action::UndoTransfer,
    ];
    const ACTOR: uuid::Uuid = uuid::Uuid::from_u128(1);
    const OTHER: uuid::Uuid = uuid::Uuid::from_u128(2);

    fn row(author: uuid::Uuid, visibility: Visibility) -> Option<Row> {
        Some(Row { author, visibility })
    }

    /// What a member of either role may do to their own row, or with no row (`None`).
    fn own(role: Role, action: Action, visibility: Option<Visibility>) -> Decision {
        let owner = role == Role::Owner;
        let shared = visibility == Some(Visibility::Workspace);
        let allowed = match action {
            Action::DecideTransfer | Action::UndoTransfer | Action::UpdateAccount | Action::DecideAccountShare => owner,
            Action::ShareAccount => !shared,
            Action::EditSchedule => owner || !shared,
            _ => true,
        };
        if allowed { Decision::Allow } else { Decision::Forbidden }
    }

    #[test]
    fn members_act_on_their_own_rows_and_non_members_act_on_none() {
        for action in ACTIONS {
            for role in [Role::Owner, Role::Member] {
                assert_eq!(
                    decide(ACTOR, Some(role), action, None),
                    own(role, action, None),
                    "{role:?} {action:?}"
                );
                for visibility in [Visibility::Private, Visibility::Workspace] {
                    assert_eq!(
                        decide(ACTOR, Some(role), action, row(ACTOR, visibility)),
                        own(role, action, Some(visibility)),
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
            Action::View | Action::EditPost | Action::ReadMedia | Action::PublishPost | Action::Deliver => {
                (Allow, Allow)
            }
            Action::DeletePost
            | Action::CancelPost
            | Action::DeleteMedia
            | Action::DecideTransfer
            | Action::UndoTransfer
            | Action::EditSchedule
            | Action::UpdateAccount
            | Action::DecideAccountShare
            | Action::Disconnect => (Allow, Forbidden),
            Action::RequestTransfer
            | Action::Connect
            | Action::UploadMedia
            | Action::ShareAccount
            | Action::WithdrawAccountShare => (Forbidden, Forbidden),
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
    fn a_post_goes_out_only_through_an_account_its_sender_may_use() {
        use Decision::{Allow, Forbidden, Hidden};
        let account = |connector, visibility, members_can_publish| Grant {
            connector,
            visibility,
            members_can_publish,
        };
        let post = |author, visibility| Row { author, visibility };
        let cases = [
            // A private account carries only what its connector wrote.
            (
                Role::Member,
                post(ACTOR, Visibility::Workspace),
                account(ACTOR, Visibility::Private, false),
                Allow,
            ),
            (
                Role::Member,
                post(ACTOR, Visibility::Private),
                account(ACTOR, Visibility::Private, false),
                Allow,
            ),
            (
                Role::Owner,
                post(OTHER, Visibility::Workspace),
                account(ACTOR, Visibility::Private, false),
                Forbidden,
            ),
            // Someone else's private account is out of reach, owners included.
            (
                Role::Owner,
                post(ACTOR, Visibility::Workspace),
                account(OTHER, Visibility::Private, false),
                Hidden,
            ),
            // A shared account is an owner's, and a member's once the switch is on.
            (
                Role::Owner,
                post(OTHER, Visibility::Workspace),
                account(OTHER, Visibility::Workspace, false),
                Allow,
            ),
            (
                Role::Member,
                post(ACTOR, Visibility::Workspace),
                account(OTHER, Visibility::Workspace, false),
                Forbidden,
            ),
            (
                Role::Member,
                post(OTHER, Visibility::Workspace),
                account(OTHER, Visibility::Workspace, true),
                Allow,
            ),
            (
                Role::Member,
                post(ACTOR, Visibility::Private),
                account(OTHER, Visibility::Workspace, true),
                Allow,
            ),
            // A private post is its author's alone, whatever the account.
            (
                Role::Owner,
                post(OTHER, Visibility::Private),
                account(ACTOR, Visibility::Workspace, true),
                Hidden,
            ),
            (
                Role::Member,
                post(OTHER, Visibility::Private),
                account(ACTOR, Visibility::Private, false),
                Hidden,
            ),
        ];
        for (role, post, account, expected) in cases {
            assert_eq!(
                publish_through(ACTOR, role, post, account),
                expected,
                "{role:?} {post:?} {account:?}"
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
