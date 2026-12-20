//! Capability links contain no address and can only suppress their own subscriber.
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};

/// Unsubscribe links stay usable for one year, so a link recovered from an old message, a
/// mailbox, or a log archive stops working.
pub const LINK_TTL_SECONDS: i64 = 365 * 24 * 60 * 60;

#[derive(Serialize, Deserialize)]
pub struct Grant {
    pub workspace: u64,
    pub subscriber: u64,
    #[serde(default)]
    pub expires_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkState {
    Valid,
    Expired,
    Invalid,
}

pub fn link_token(workspace: u64, subscriber: u64) -> laravel::Result<String> {
    let expires_at = laravel::now().timestamp().as_second() + LINK_TTL_SECONDS;
    Ok(URL_SAFE_NO_PAD.encode(laravel::crypt::encrypt(Grant {
        workspace,
        subscriber,
        expires_at,
    })?))
}

pub fn open_link(token: &str) -> Result<Grant, LinkState> {
    let Ok(decoded) = URL_SAFE_NO_PAD.decode(token) else {
        return Err(LinkState::Invalid);
    };
    let Ok(encrypted) = std::str::from_utf8(&decoded) else {
        return Err(LinkState::Invalid);
    };
    let Ok(grant) = laravel::crypt::decrypt::<Grant>(encrypted) else {
        return Err(LinkState::Invalid);
    };
    if grant.expires_at <= laravel::now().timestamp().as_second() {
        return Err(LinkState::Expired);
    }
    Ok(grant)
}

pub(crate) async fn apply(token: &str) -> laravel::Result<()> {
    let grant = open_link(token).map_err(|_| laravel::abort(404))?;
    laravel::db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_subscribers SET status='unsubscribed',unsubscribed_at=COALESCE(unsubscribed_at,$1) WHERE workspace_id=$2 AND id=$3 RETURNING id")
            .bind(laravel::now().timestamp().as_second()).bind(grant.workspace).bind(grant.subscriber)
            .select_one().await?.ok_or_else(||laravel::abort(404))?;
        crate::outbox::enqueue(tx,&super::Changed{workspace_id:grant.workspace,action:"subscriber_unsubscribed"}).await?;
        Ok(())
    }).await
}
