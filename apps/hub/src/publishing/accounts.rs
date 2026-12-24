//! Channel accounts (step 5 of `docs/architecture/social-ownership-and-accounts.md`). Until 5b, every
//! account is private to the member who connected it and is used exactly like the legacy
//! connection it replaced: one per member and network.

use super::{application::Author, infrastructure::driver, now};
use laravel::db::Transaction;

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
             expires_at, display_name, avatar_url, scopes, connected_at, updated_by, updated_at)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$2,$12)
         ON CONFLICT (workspace_id, connected_by, provider) WHERE visibility = 'private' DO UPDATE SET
            provider_account_id = excluded.provider_account_id, driver = excluded.driver,
            delivery_target = excluded.delivery_target, credential = excluded.credential,
            expires_at = excluded.expires_at, display_name = excluded.display_name,
            avatar_url = excluded.avatar_url, scopes = excluded.scopes, health = 'connected',
            connected_at = excluded.connected_at, updated_by = excluded.updated_by,
            updated_at = excluded.updated_at",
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
    tx.query(
        "DELETE FROM social_accounts
          WHERE workspace_id=$1 AND connected_by=$2 AND provider=$3 AND visibility='private'",
    )
    .bind(author.workspace)
    .bind(author.user)
    .bind(author.network())
    .statement()
    .await?;
    tx.query(
        "UPDATE publications SET state='cancelled' WHERE state IN ('queued','scheduled')
         AND post_id IN (SELECT id FROM posts WHERE workspace_id=$1 AND user_id=$2 AND network=$3)",
    )
    .bind(author.workspace)
    .bind(author.user)
    .bind(author.network())
    .statement()
    .await?;
    Ok(())
}

/// The author's account that can deliver now to `target`: its id and provider identity.
pub(crate) async fn usable(
    tx: &mut Transaction<'_>,
    author: Author,
    target: &str,
) -> laravel::Result<Option<(uuid::Uuid, String)>> {
    let row = tx
        .query(
            "SELECT id, provider_account_id FROM social_accounts
              WHERE workspace_id=$1 AND connected_by=$2 AND provider=$3 AND visibility='private'
                AND driver=$4 AND expires_at>$5 AND delivery_target=$6",
        )
        .bind(author.workspace)
        .bind(author.user)
        .bind(author.network())
        .bind(driver(author.threads))
        .bind(now())
        .bind(target)
        .select_one()
        .await?;
    row.map(|row| Ok((row.try_get("id")?, row.try_get("provider_account_id")?)))
        .transpose()
}

/// Whether the author's account still has the identity a claim used and has not expired.
pub(crate) async fn still_connected(
    tx: &mut Transaction<'_>,
    author: Author,
    subject: String,
) -> laravel::Result<bool> {
    let connected = tx
        .query(
            "SELECT EXISTS(SELECT FROM social_accounts
              WHERE workspace_id=$1 AND connected_by=$2 AND provider=$3 AND visibility='private'
                AND provider_account_id=$4 AND expires_at>$5)",
        )
        .bind(author.workspace)
        .bind(author.user)
        .bind(author.network())
        .bind(subject)
        .bind(now())
        .scalar::<bool>()
        .await?;
    Ok(connected == Some(true))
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
