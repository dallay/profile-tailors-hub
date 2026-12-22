//! Capability links contain no address and can only suppress their own subscriber.
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};

/// Unsubscribe links stay usable for one year, so a link recovered from an old message, a
/// mailbox, or a log archive stops working.
pub const LINK_TTL_SECONDS: i64 = 365 * 24 * 60 * 60;

#[derive(Serialize, Deserialize)]
pub struct Grant {
    pub workspace: uuid::Uuid,
    pub subscriber: uuid::Uuid,
    #[serde(default)]
    pub expires_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkState {
    Valid,
    Expired,
    Invalid,
}

pub fn link_token(workspace: uuid::Uuid, subscriber: uuid::Uuid) -> laravel::Result<String> {
    let expires_at = laravel::now().timestamp().as_second() + LINK_TTL_SECONDS;
    Ok(URL_SAFE_NO_PAD.encode(laravel::crypt::encrypt(Grant {
        workspace,
        subscriber,
        expires_at,
    })?))
}

#[derive(Deserialize)]
#[serde(untagged)]
pub(crate) enum Claims {
    Current(Grant),
    Legacy {
        workspace: i64,
        subscriber: i64,
        #[serde(default)]
        expires_at: i64,
    },
}

pub(crate) fn open_link(token: &str) -> Result<Claims, LinkState> {
    let Ok(decoded) = URL_SAFE_NO_PAD.decode(token) else {
        return Err(LinkState::Invalid);
    };
    let Ok(encrypted) = std::str::from_utf8(&decoded) else {
        return Err(LinkState::Invalid);
    };
    let Ok(grant) = laravel::crypt::decrypt::<Claims>(encrypted) else {
        return Err(LinkState::Invalid);
    };
    let expires_at = match &grant {
        Claims::Current(current) => current.expires_at,
        Claims::Legacy { expires_at, .. } => *expires_at,
    };
    if expires_at <= laravel::now().timestamp().as_second() {
        return Err(LinkState::Expired);
    }
    Ok(grant)
}

pub(crate) async fn apply(token: &str) -> laravel::Result<()> {
    let grant = open_link(token).map_err(|_| laravel::abort(404))?;
    laravel::db::transaction(async move |tx| {
        let grant = match grant {
            Claims::Current(grant) => grant,
            Claims::Legacy { workspace, subscriber, expires_at } => {
                let row = tx.query("SELECT workspace_id,subscriber_id FROM newsletter_legacy_unsubscribe
                                    WHERE legacy_workspace=$1 AND legacy_subscriber=$2")
                    .bind(workspace).bind(subscriber).select_one().await?
                    .ok_or_else(|| laravel::abort(404))?;
                Grant { workspace: row.try_get("workspace_id")?, subscriber: row.try_get("subscriber_id")?, expires_at }
            }
        };
        tx.query("UPDATE newsletter_subscribers SET status='unsubscribed',unsubscribed_at=COALESCE(unsubscribed_at,$1) WHERE workspace_id=$2 AND id=$3 RETURNING id")
            .bind(laravel::now().timestamp().as_second()).bind(grant.workspace).bind(grant.subscriber)
            .select_one().await?.ok_or_else(||laravel::abort(404))?;
        crate::outbox::enqueue(tx,&super::Changed{workspace_id:grant.workspace,action:"subscriber_unsubscribed"}).await?;
        Ok(())
    }).await
}
