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

/// The headers that let a mail client offer its own unsubscribe button. RFC 8058 requires one
/// HTTPS URI for one-click, so a plain HTTP link keeps only the human `List-Unsubscribe` link.
pub(crate) fn headers(link: &str) -> Vec<(String, String)> {
    let mut headers = vec![("List-Unsubscribe".to_owned(), format!("<{link}>"))];
    if link.starts_with("https://") {
        headers.push((
            "List-Unsubscribe-Post".to_owned(),
            "List-Unsubscribe=One-Click".to_owned(),
        ));
    }
    headers
}

/// Who a link belongs to, so the rate limit counts per reader rather than per mail provider
/// address. Links that cannot be opened have no owner.
pub(crate) fn link_owner(token: &str) -> Option<String> {
    match open_link(token).ok()? {
        Claims::Current(grant) => Some(format!("{}:{}", grant.workspace, grant.subscriber)),
        Claims::Legacy {
            workspace, subscriber, ..
        } => Some(format!("legacy:{workspace}:{subscriber}")),
    }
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
        let subscriber = tx.query("SELECT status FROM newsletter_subscribers WHERE workspace_id=$1 AND id=$2 FOR UPDATE")
            .bind(grant.workspace).bind(grant.subscriber)
            .select_one().await?.ok_or_else(||laravel::abort(404))?;
        // Mail clients may post the same link again; a repeat changes nothing and reports success.
        if subscriber.try_get::<String>("status")? == "unsubscribed" {
            return Ok(());
        }
        tx.query("UPDATE newsletter_subscribers SET status='unsubscribed',unsubscribed_at=COALESCE(unsubscribed_at,$1) WHERE workspace_id=$2 AND id=$3")
            .bind(laravel::now().timestamp().as_second()).bind(grant.workspace).bind(grant.subscriber)
            .statement().await?;
        crate::outbox::enqueue(tx,&super::Changed{workspace_id:grant.workspace,action:"subscriber_unsubscribed"}).await?;
        Ok(())
    }).await
}
