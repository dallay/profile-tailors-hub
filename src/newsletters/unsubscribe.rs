//! Capability links contain no address and can only suppress their own subscriber.
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Grant {
    workspace: u64,
    subscriber: u64,
}

pub fn link_token(workspace: u64, subscriber: u64) -> laravel::Result<String> {
    Ok(URL_SAFE_NO_PAD.encode(laravel::crypt::encrypt(Grant { workspace, subscriber })?))
}

pub(crate) async fn apply(token: &str) -> laravel::Result<()> {
    let encoded = URL_SAFE_NO_PAD.decode(token).map_err(|_| laravel::abort(404))?;
    let encrypted = std::str::from_utf8(&encoded).map_err(|_| laravel::abort(404))?;
    let grant: Grant = laravel::crypt::decrypt(encrypted).map_err(|_| laravel::abort(404))?;
    laravel::db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_subscribers SET status='unsubscribed',unsubscribed_at=COALESCE(unsubscribed_at,$1) WHERE workspace_id=$2 AND id=$3 RETURNING id")
            .bind(laravel::now().timestamp().as_second()).bind(grant.workspace).bind(grant.subscriber)
            .select_one().await?.ok_or_else(||laravel::abort(404))?;
        crate::outbox::enqueue(tx,&super::Changed{workspace_id:grant.workspace,action:"subscriber_unsubscribed"}).await?;
        Ok(())
    }).await
}
