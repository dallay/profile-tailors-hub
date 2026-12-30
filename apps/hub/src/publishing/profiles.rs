//! Keeps the name and picture of channel accounts current. A provider tells us both only when a
//! member connects, and people change their photo, while LinkedIn's picture links also expire. So
//! a scheduled task asks again, but only for accounts read more than a week ago and only a few per
//! run; a picture that no longer loads may ask for an earlier look, at most once a day. Pages never
//! call a provider.

use super::{
    access::{Access, Action},
    accounts::{self, Lock},
    infrastructure::{self, ProfileLookup},
    now,
};
use laravel::db::{self, FromRow, Transaction};

const DAY: i64 = 24 * 60 * 60;
/// How long a profile read stays fresh.
const STALE_AFTER: i64 = 7 * DAY;
/// How soon after a read a picture that fails to load may ask for another.
const HINT_COOLDOWN: i64 = DAY;
/// The most accounts one run asks about.
const BATCH: i64 = 25;

#[derive(FromRow)]
struct Due {
    id: uuid::Uuid,
    provider: String,
    delivery_target: String,
    credential: String,
}

/// Reads the profile of the accounts whose turn it is, and returns how many it updated. Each
/// account is stamped as it is claimed, so overlapping runs never ask twice and a provider that
/// fails waits for the next turn instead of being retried at once.
pub async fn refresh_due() -> laravel::Result<usize> {
    let current = now();
    let due = db::transaction(async move |tx| {
        tx.query(
            "UPDATE social_accounts a SET profile_checked_at=$1
               FROM (SELECT id FROM social_accounts
                      WHERE health='connected' AND driver<>'simulated' AND expires_at>$1
                        AND (profile_checked_at IS NULL OR profile_checked_at<$2)
                      ORDER BY profile_checked_at NULLS FIRST, id
                      LIMIT $3 FOR UPDATE SKIP LOCKED) due
              WHERE a.id=due.id
          RETURNING a.id, a.provider, a.delivery_target, a.credential",
        )
        .bind(current)
        .bind(current - STALE_AFTER)
        .bind(BATCH)
        .select_as::<Due>()
        .await
    })
    .await?;
    let mut updated = 0;
    for account in due {
        let threads = account.provider == "threads";
        // A credential works only against the target it was issued for.
        if infrastructure::delivery_target(threads) != Some(account.delivery_target.as_str()) {
            continue;
        }
        match infrastructure::current_profile(threads, &account.credential).await {
            ProfileLookup::Found { name, picture } => {
                if store(account.id, &account.credential, name, picture).await? {
                    updated += 1;
                }
            }
            ProfileLookup::Rejected => accounts::needs_reconnect(account.id, account.credential).await?,
            ProfileLookup::Unavailable => {}
        }
    }
    Ok(updated)
}

/// Saves what the provider said. A reconnect since the claim replaced the credential and already
/// wrote a fresher profile, so it is left alone. A provider that sends no name keeps the old one;
/// one that sends no picture means the member removed theirs.
async fn store(
    id: uuid::Uuid,
    credential: &str,
    name: Option<String>,
    picture: Option<String>,
) -> laravel::Result<bool> {
    let credential = credential.to_owned();
    db::transaction(async move |tx| {
        let changed = tx
            .query(
                "UPDATE social_accounts SET display_name=COALESCE($3, display_name), avatar_url=$4
                  WHERE id=$1 AND credential=$2",
            )
            .bind(id)
            .bind(credential)
            .bind(name)
            .bind(picture)
            .statement()
            .await?
            .rows_affected();
        Ok(changed > 0)
    })
    .await
}

/// Asks for an early look at an account's profile, as when its picture no longer loads. Anyone
/// who may see the account may ask; a read in the last day already answered, so the ask is ignored.
pub(crate) async fn request_refresh(
    tx: &mut Transaction<'_>,
    access: Access,
    (workspace, id): (uuid::Uuid, uuid::Uuid),
) -> laravel::Result<()> {
    let account = accounts::find(tx, workspace, id, Lock::Share)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    access.row(Action::View, account.grant.row())?;
    tx.query("UPDATE social_accounts SET profile_checked_at=NULL WHERE id=$1 AND profile_checked_at<$2")
        .bind(id)
        .bind(now() - HINT_COOLDOWN)
        .statement()
        .await?;
    Ok(())
}
