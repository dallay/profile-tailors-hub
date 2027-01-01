//! Channel accounts (step 5 of `docs/architecture/social-ownership-and-accounts.md`). A member's
//! connection is a private account, one per member and network, that only they publish through.
//! Its connector may share it with the workspace (a member's share waits for an owner); then
//! owners, and members when the switch is on, publish through it, and its schedule and switch are an owner's to change.

use super::{
    access::{Access, Action, Grant, Visibility},
    application::Author,
    infrastructure::driver,
    now, schedule,
};
use laravel::db::{FromRow, Transaction};
use serde::Serialize;

/// An account a post may be sent through, as the publishing rules and the queue need it. It holds
/// no credential.
pub(crate) struct Account {
    pub id: uuid::Uuid,
    pub grant: Grant,
    pub provider: String,
    pub subject: String,
    pub driver: String,
    pub delivery_target: String,
    pub expires_at: i64,
    pub scopes: Option<String>,
}

impl Account {
    /// Whether a post queued now on this channel could go out through it.
    pub(crate) fn delivers(&self, author: Author, target: &str) -> bool {
        self.provider == author.network()
            && self.driver == driver(author.threads)
            && self.delivery_target == target
            && self.expires_at > now()
    }

    /// Whether this account can publish follow-up replies in a Threads chain.
    pub(crate) fn supports_replies(&self) -> bool {
        supports_replies(&self.provider, &self.driver, self.scopes.as_deref())
    }

    /// Where its posting schedule lives: a private account keeps its connector's legacy one.
    pub(crate) fn schedule(&self, workspace: uuid::Uuid) -> schedule::Key<'_> {
        match self.grant.visibility {
            Visibility::Private => schedule::Key::Member {
                workspace,
                user: self.grant.connector,
                network: &self.provider,
            },
            Visibility::Workspace => schedule::Key::Account(self.id),
        }
    }
}

pub(crate) fn supports_replies(provider: &str, driver: &str, scopes: Option<&str>) -> bool {
    if provider != "threads" {
        return false;
    }
    match scopes {
        Some(scopes) => scopes
            .split([',', ' '])
            .any(|scope| scope == super::threads::MANAGE_REPLIES_SCOPE),
        None => driver == "simulated",
    }
}

/// How a read locks the account row. Every Social request has already locked the workspace, so
/// this only keeps the row steady for the rest of the transaction.
#[derive(Clone, Copy)]
pub(crate) enum Lock {
    Share,
    Update,
}

macro_rules! account_query {
    ($lock:literal) => {
        concat!(
            "SELECT id, connected_by, visibility, members_can_publish, provider, provider_account_id,
                driver, delivery_target, expires_at, scopes FROM social_accounts WHERE id=$1 AND workspace_id=$2 ",
            $lock
        )
    };
}

fn account(row: &laravel::db::Row) -> laravel::Result<Account> {
    Ok(Account {
        id: row.try_get("id")?,
        grant: Grant {
            connector: row.try_get("connected_by")?,
            visibility: Visibility::stored(&row.try_get::<String>("visibility")?),
            members_can_publish: row.try_get("members_can_publish")?,
        },
        provider: row.try_get("provider")?,
        subject: row.try_get("provider_account_id")?,
        driver: row.try_get("driver")?,
        delivery_target: row.try_get("delivery_target")?,
        expires_at: row.try_get("expires_at")?,
        scopes: row.try_get("scopes")?,
    })
}

/// An account of `workspace` by id, whoever may see it.
pub(crate) async fn find(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    id: uuid::Uuid,
    lock: Lock,
) -> laravel::Result<Option<Account>> {
    let sql = match lock {
        Lock::Share => account_query!("FOR SHARE"),
        Lock::Update => account_query!("FOR UPDATE"),
    };
    let row = tx.query(sql).bind(id).bind(workspace).select_one().await?;
    row.as_ref().map(account).transpose()
}

/// The account a request names, or the actor's default one for the channel when it names none.
/// Another member's private account answers 404, like any private row.
pub(crate) async fn resolve(
    tx: &mut Transaction<'_>,
    access: Access,
    actor: Author,
    requested: Option<uuid::Uuid>,
    lock: Lock,
) -> laravel::Result<Option<Account>> {
    let id = match requested {
        Some(id) => Some(id),
        None => default_id(tx, access, actor).await?,
    };
    let Some(id) = id else { return Ok(None) };
    let found = find(tx, actor.workspace, id, lock).await?;
    match found {
        Some(account) if access.decide(Action::View, account.grant.row()) == super::access::Decision::Allow => {
            Ok(Some(account))
        }
        _ if requested.is_some() => Err(laravel::abort(404)),
        _ => Ok(None),
    }
}

#[derive(FromRow)]
struct Candidate {
    id: uuid::Uuid,
    connected_by: uuid::Uuid,
    visibility: String,
    members_can_publish: bool,
}

/// The account the actor's posts on a channel go out through when they name none: their own
/// private account, else the oldest shared account they may publish through. Sharing an account
/// therefore keeps its connector publishing through it, and the page always shows which profile
/// that is.
async fn default_id(tx: &mut Transaction<'_>, access: Access, actor: Author) -> laravel::Result<Option<uuid::Uuid>> {
    let candidates = tx
        .query(
            "SELECT id, connected_by, visibility, members_can_publish FROM social_accounts
              WHERE workspace_id=$1 AND provider=$3
                AND ((connected_by=$2 AND visibility='private') OR visibility='workspace')
              ORDER BY visibility='private' DESC, connected_at, id",
        )
        .bind(actor.workspace)
        .bind(actor.user)
        .bind(actor.network())
        .select_as::<Candidate>()
        .await?;
    Ok(candidates
        .into_iter()
        .find(|candidate| {
            access.may_use(Grant {
                connector: candidate.connected_by,
                visibility: Visibility::stored(&candidate.visibility),
                members_can_publish: candidate.members_can_publish,
            })
        })
        .map(|candidate| candidate.id))
}

/// The account a claim used, locked for the rest of the check: who may publish through it, as
/// long as it still has the provider identity `subject` and has not expired.
pub(crate) async fn grant(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    id: uuid::Uuid,
    subject: Option<&str>,
) -> laravel::Result<Option<Grant>> {
    let found = find(tx, workspace, id, Lock::Share).await?;
    Ok(found
        .filter(|account| subject.is_none_or(|subject| account.subject == subject) && account.expires_at > now())
        .map(|account| account.grant))
}

/// What a provider told us when the member connected. It holds the token, so it is never
/// serialized or sent to a browser.
pub(crate) struct Profile {
    pub subject: String,
    pub token: String,
    pub expires_at: i64,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    /// As the provider reported them; `None` when it reported none.
    pub scopes: Option<String>,
}

impl Profile {
    /// An identity the provider vouched for, with nothing else reported.
    pub fn bare(subject: String, token: String, expires_at: i64) -> Self {
        Self {
            subject,
            token,
            expires_at,
            display_name: None,
            avatar_url: None,
            scopes: None,
        }
    }
}

/// Connects, or reconnects, the author's private account for their network.
pub(crate) async fn connect(
    tx: &mut Transaction<'_>,
    author: Author,
    profile: Profile,
    target: &str,
) -> laravel::Result<()> {
    let encrypted = laravel::crypt::encrypt_string(&profile.token)?;
    tx.query(
        "INSERT INTO social_accounts
            (workspace_id, connected_by, provider, provider_account_id, driver, delivery_target, credential,
             expires_at, display_name, avatar_url, scopes, connected_at, updated_by, updated_at, profile_checked_at)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$2,$12,$12)
         ON CONFLICT (workspace_id, connected_by, provider) WHERE visibility = 'private' DO UPDATE SET
            provider_account_id = excluded.provider_account_id, driver = excluded.driver,
            delivery_target = excluded.delivery_target, credential = excluded.credential,
            expires_at = excluded.expires_at, display_name = excluded.display_name,
            avatar_url = excluded.avatar_url, scopes = excluded.scopes, health = 'connected',
            connected_at = excluded.connected_at, updated_by = excluded.updated_by,
            updated_at = excluded.updated_at, profile_checked_at = excluded.profile_checked_at",
    )
    .bind(author.workspace)
    .bind(author.user)
    .bind(author.network())
    .bind(profile.subject)
    .bind(driver(author.threads))
    .bind(target)
    .bind(encrypted)
    .bind(profile.expires_at)
    .bind(profile.display_name)
    .bind(profile.avatar_url)
    .bind(profile.scopes)
    .bind(now())
    .statement()
    .await?;
    Ok(())
}

/// Removes the author's private account for their network and cancels what was waiting to go
/// out through it.
pub(crate) async fn disconnect(tx: &mut Transaction<'_>, author: Author) -> laravel::Result<()> {
    let own = tx
        .query(
            "SELECT id FROM social_accounts
              WHERE workspace_id=$1 AND connected_by=$2 AND provider=$3 AND visibility='private' FOR UPDATE",
        )
        .bind(author.workspace)
        .bind(author.user)
        .bind(author.network())
        .scalar::<uuid::Uuid>()
        .await?;
    // Posts queued before the account existed carry no account; they were the author's own.
    tx.query(
        "UPDATE publications SET state='cancelled' WHERE state IN ('queued','scheduled')
         AND (account_id = $4 OR (account_id IS NULL
              AND post_id IN (SELECT id FROM posts WHERE workspace_id=$1 AND user_id=$2 AND network=$3)))",
    )
    .bind(author.workspace)
    .bind(author.user)
    .bind(author.network())
    .bind(own)
    .statement()
    .await?;
    if let Some(own) = own {
        remove_row(tx, own).await?;
    }
    Ok(())
}

/// Removes an account by id and cancels what was waiting to go out through it.
pub(crate) async fn remove(
    tx: &mut Transaction<'_>,
    access: Access,
    workspace: uuid::Uuid,
    id: uuid::Uuid,
) -> laravel::Result<()> {
    let account = find(tx, workspace, id, Lock::Update)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    access.row(Action::Disconnect, account.grant.row())?;
    tx.query("UPDATE publications SET state='cancelled' WHERE state IN ('queued','scheduled') AND account_id=$1")
        .bind(id)
        .statement()
        .await?;
    remove_row(tx, id).await
}

async fn remove_row(tx: &mut Transaction<'_>, id: uuid::Uuid) -> laravel::Result<()> {
    tx.query("DELETE FROM social_accounts WHERE id=$1")
        .bind(id)
        .statement()
        .await?;
    Ok(())
}

/// Shares a private account with the workspace, once its connector consented and, for a member, an
/// owner approved; the caller checked both and holds the account `FOR UPDATE`. Its schedule moves
/// with it, and the legacy connection the 5a mirror kept for it goes away, so older code never sends
/// through it. Another shared account with the same provider identity answers 409. `by` is who
/// shared it: the connector, or the owner who approved their request.
pub(crate) async fn share(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    account: &Account,
    by: uuid::Uuid,
) -> laravel::Result<()> {
    let id = account.id;
    let taken = tx
        .query(
            "SELECT EXISTS(SELECT FROM social_accounts WHERE workspace_id=$1 AND provider=$2
                AND provider_account_id=$3 AND visibility='workspace')",
        )
        .bind(workspace)
        .bind(&account.provider)
        .bind(&account.subject)
        .scalar::<bool>()
        .await?;
    if taken == Some(true) {
        return Err(laravel::abort(409));
    }
    tx.query("UPDATE social_accounts SET visibility='workspace', updated_by=$2, updated_at=$3 WHERE id=$1")
        .bind(id)
        .bind(by)
        .bind(now())
        .statement()
        .await?;
    // Posts queued by code from before accounts carry no account; the worker finds them through
    // the private account, so they follow it now that it is shared.
    tx.query(
        "UPDATE publications d SET account_id=$1 FROM posts p
          WHERE p.id=d.post_id AND d.account_id IS NULL AND d.state IN ('queued','scheduled')
            AND p.workspace_id=$2 AND p.user_id=$3 AND p.network=$4 AND d.subject=$5",
    )
    .bind(id)
    .bind(workspace)
    .bind(account.grant.connector)
    .bind(&account.provider)
    .bind(&account.subject)
    .statement()
    .await?;
    schedule::share(tx, workspace, account.grant.connector, &account.provider, id).await
}

/// Makes a shared account private to its connector again. The connector may, and so may an owner,
/// but the account always returns to its connector: the credential is their identity, so an owner
/// never takes it over. Its schedule goes back with it and the switch resets. Posts that someone
/// else scheduled through it, or that someone else wrote, could not go out through a personal
/// profile, so they are cancelled; the connector's own keep their place. A delivery the worker
/// already claimed cannot be recalled, and an uncertain one is never replayed.
///
/// The connector may have connected another private account for the network since; a member has
/// one private account per network, so that answers 409 until they disconnect one of them.
pub(crate) async fn unshare(
    tx: &mut Transaction<'_>,
    access: Access,
    actor: uuid::Uuid,
    (workspace, id): (uuid::Uuid, uuid::Uuid),
) -> laravel::Result<()> {
    let account = find(tx, workspace, id, Lock::Update)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    access.row(Action::UnshareAccount, account.grant.row())?;
    if account.grant.visibility != Visibility::Workspace {
        return Err(laravel::abort(422));
    }
    let connector = account.grant.connector;
    let has_private = tx
        .query(
            "SELECT EXISTS(SELECT FROM social_accounts WHERE workspace_id=$1 AND connected_by=$2
                AND provider=$3 AND visibility='private')",
        )
        .bind(workspace)
        .bind(connector)
        .bind(&account.provider)
        .scalar::<bool>()
        .await?;
    if has_private == Some(true) {
        return Err(laravel::abort(409));
    }
    // A post queued by code from before accounts has no publisher; it was its author's own.
    tx.query(
        "UPDATE publications d SET state='cancelled' FROM posts p
          WHERE p.id=d.post_id AND d.account_id=$1 AND d.state IN ('queued','scheduled')
            AND (p.created_by<>$2 OR COALESCE(d.scheduled_by, p.created_by)<>$2)",
    )
    .bind(id)
    .bind(connector)
    .statement()
    .await?;
    schedule::unshare(tx, workspace, connector, &account.provider, id).await?;
    tx.query(
        "UPDATE social_accounts SET visibility='private', members_can_publish=false, updated_by=$2, updated_at=$3
          WHERE id=$1",
    )
    .bind(id)
    .bind(actor)
    .bind(now())
    .statement()
    .await?;
    Ok(())
}

/// A change to a shared account.
#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Change {
    pub members_can_publish: bool,
}

/// Turns publishing by members on or off for a shared account.
pub(crate) async fn update(
    tx: &mut Transaction<'_>,
    access: Access,
    actor: uuid::Uuid,
    (workspace, id): (uuid::Uuid, uuid::Uuid),
    members_can_publish: bool,
) -> laravel::Result<()> {
    let account = find(tx, workspace, id, Lock::Update)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    access.row(Action::UpdateAccount, account.grant.row())?;
    if account.grant.visibility != Visibility::Workspace {
        return Err(laravel::abort(422));
    }
    tx.query("UPDATE social_accounts SET members_can_publish=$2, updated_by=$3, updated_at=$4 WHERE id=$1")
        .bind(id)
        .bind(members_can_publish)
        .bind(actor)
        .bind(now())
        .statement()
        .await?;
    Ok(())
}

impl Listed {
    /// Marks the accounts the reader's channels post through.
    pub(crate) fn mark_posting(&mut self, channels: [Option<uuid::Uuid>; 2]) {
        self.posting = channels.contains(&Some(self.id));
    }

    /// Whether the reader may publish through this shared account on `network`.
    pub(crate) fn shared_for(&self, network: &str) -> bool {
        self.visibility == "workspace" && self.can_publish && self.provider == network
    }
}

#[derive(FromRow)]
struct Stored {
    id: uuid::Uuid,
    provider: String,
    provider_account_id: String,
    driver: String,
    delivery_target: String,
    display_name: Option<String>,
    avatar_url: Option<String>,
    health: String,
    expires_at: i64,
    scopes: Option<String>,
    visibility: String,
    members_can_publish: bool,
    connected_by: uuid::Uuid,
    connected_at: i64,
}

/// An account on the Publishing page, with what the reader may do through it. It carries no
/// credential, and the flags only shape the page: every request is decided again.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Listed {
    id: uuid::Uuid,
    provider: String,
    display_name: Option<String>,
    avatar_url: Option<String>,
    health: String,
    expires_at: i64,
    supports_replies: bool,
    visibility: String,
    members_can_publish: bool,
    mine: bool,
    can_publish: bool,
    can_manage: bool,
    /// Whether the reader may consent to share it: only its connector, while it is private.
    can_share: bool,
    /// Whether the reader may make it private again: its connector or an owner, while it is shared.
    can_unshare: bool,
    /// Whether the reader's posts on its network go out through it unless they pick another.
    posting: bool,
}

/// All accounts the reader may see, plus the default account resolved for each channel.
pub(crate) struct VisibleAccounts {
    pub listed: Vec<Listed>,
    pub linkedin_default: Option<Account>,
    pub threads_default: Option<Account>,
}

fn default_account(stored: &[Stored], access: Access, actor: uuid::Uuid, provider: &str) -> Option<Account> {
    stored
        .iter()
        .filter(|entry| {
            entry.provider == provider
                && ((entry.connected_by == actor && entry.visibility == "private") || entry.visibility == "workspace")
        })
        .filter(|entry| {
            let grant = Grant {
                connector: entry.connected_by,
                visibility: Visibility::stored(&entry.visibility),
                members_can_publish: entry.members_can_publish,
            };
            access.may_use(grant) && access.decide(Action::View, grant.row()) == super::access::Decision::Allow
        })
        .min_by_key(|entry| (entry.visibility != "private", entry.connected_at, entry.id))
        .map(|entry| Account {
            id: entry.id,
            grant: Grant {
                connector: entry.connected_by,
                visibility: Visibility::stored(&entry.visibility),
                members_can_publish: entry.members_can_publish,
            },
            provider: entry.provider.clone(),
            subject: entry.provider_account_id.clone(),
            driver: entry.driver.clone(),
            delivery_target: entry.delivery_target.clone(),
            expires_at: entry.expires_at,
            scopes: entry.scopes.clone(),
        })
}

/// The accounts the reader may see: their own private ones and the workspace's, loaded once
/// `FOR SHARE` and used to resolve both channel defaults in memory.
pub(crate) async fn load_visible(
    tx: &mut Transaction<'_>,
    access: Access,
    actor: uuid::Uuid,
    workspace: uuid::Uuid,
) -> laravel::Result<VisibleAccounts> {
    let stored = tx
        .query(
            "SELECT id, provider, provider_account_id, driver, delivery_target, display_name,
                    avatar_url, health, expires_at, scopes, visibility, members_can_publish, connected_by,
                    connected_at
               FROM social_accounts WHERE workspace_id=$1 AND (visibility='workspace' OR connected_by=$2)
              ORDER BY visibility DESC, provider, display_name, id
              FOR SHARE",
        )
        .bind(workspace)
        .bind(actor)
        .select_as::<Stored>()
        .await?;
    let linkedin_default = default_account(&stored, access, actor, "linkedin");
    let threads_default = default_account(&stored, access, actor, "threads");
    let defaults = [
        linkedin_default.as_ref().map(|account| account.id),
        threads_default.as_ref().map(|account| account.id),
    ];
    let listed = stored
        .into_iter()
        .map(|entry| {
            let grant = Grant {
                connector: entry.connected_by,
                visibility: Visibility::stored(&entry.visibility),
                members_can_publish: entry.members_can_publish,
            };
            let mut item = Listed {
                mine: entry.connected_by == actor,
                can_publish: access.may_use(grant),
                can_manage: grant.visibility == Visibility::Workspace
                    && access.allows(Action::UpdateAccount, grant.row()),
                can_share: access.allows(Action::ShareAccount, grant.row()),
                can_unshare: grant.visibility == Visibility::Workspace
                    && access.allows(Action::UnshareAccount, grant.row()),
                posting: false,
                supports_replies: supports_replies(&entry.provider, &entry.driver, entry.scopes.as_deref()),
                id: entry.id,
                provider: entry.provider,
                display_name: entry.display_name,
                avatar_url: entry.avatar_url,
                health: entry.health,
                expires_at: entry.expires_at,
                visibility: entry.visibility,
                members_can_publish: entry.members_can_publish,
            };
            item.mark_posting(defaults);
            item
        })
        .collect();
    Ok(VisibleAccounts {
        listed,
        linkedin_default,
        threads_default,
    })
}

/// Whether the member shared their account for this network and has no private one for it now.
pub(crate) async fn shared_by(tx: &mut Transaction<'_>, author: Author) -> laravel::Result<bool> {
    let shared = tx
        .query(
            "SELECT COALESCE(bool_or(visibility='workspace') AND NOT bool_or(visibility='private'), false)
               FROM social_accounts WHERE workspace_id=$1 AND connected_by=$2 AND provider=$3",
        )
        .bind(author.workspace)
        .bind(author.user)
        .bind(author.network())
        .scalar::<bool>()
        .await?;
    Ok(shared == Some(true))
}

/// The networks whose account for this member has expired.
pub(crate) async fn expired(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    at: i64,
) -> laravel::Result<Vec<String>> {
    tx.query(
        "SELECT provider FROM social_accounts
          WHERE workspace_id=$1 AND connected_by=$2 AND visibility='private' AND expires_at<=$3
          ORDER BY provider",
    )
    .bind(workspace)
    .bind(user)
    .bind(at)
    .select_as::<String>()
    .await
}

/// Records that the credential a delivery used no longer works. A reconnect since then replaced
/// the credential, and a disconnect removed the account; neither is marked.
pub(crate) async fn needs_reconnect(account: uuid::Uuid, credential: String) -> laravel::Result<()> {
    laravel::db::transaction(async move |tx| {
        tx.query(
            "UPDATE social_accounts SET health='needs_reconnect', updated_at=$3
              WHERE id=$1 AND credential=$2 AND health<>'needs_reconnect'",
        )
        .bind(account)
        .bind(credential)
        .bind(now())
        .statement()
        .await?;
        Ok(())
    })
    .await
}
