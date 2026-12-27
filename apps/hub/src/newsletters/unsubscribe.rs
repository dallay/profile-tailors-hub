//! Capability links contain no address and can only suppress their own subscriber.
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};

/// Unsubscribe links stay usable for one year, so a link recovered from an old message, a
/// mailbox, or a log archive stops working.
pub const LINK_TTL_SECONDS: i64 = 365 * 24 * 60 * 60;
const CONFIRMATION_TTL_SECONDS: i64 = 15 * 60;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GrantPurpose {
    #[default]
    Delivery,
    Confirmation,
}

#[derive(Serialize, Deserialize)]
pub struct Grant {
    pub workspace: uuid::Uuid,
    pub subscriber: uuid::Uuid,
    #[serde(default)]
    pub expires_at: i64,
    #[serde(default)]
    pub consent_generation: i64,
    #[serde(default)]
    pub purpose: GrantPurpose,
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
    if link.starts_with("https://")
        && laravel::config()
            .section::<crate::config::services::NewsletterOneClick>()
            .enabled
    {
        headers.push((
            "List-Unsubscribe-Post".to_owned(),
            "List-Unsubscribe=One-Click".to_owned(),
        ));
    }
    headers
}

/// The ids sealed in a link, read without the database, so lookups per link can be limited
/// before any query runs. Links that cannot be opened have none.
pub(crate) fn sealed_ids(token: &str) -> Option<String> {
    match open_link(token).ok()? {
        Claims::Current(grant) => Some(format!("{}:{}", grant.workspace, grant.subscriber)),
        Claims::Legacy {
            workspace, subscriber, ..
        } => Some(format!("legacy:{workspace}:{subscriber}")),
    }
}

/// The reader a link belongs to, as their workspace and subscriber ids, so the rate limit counts
/// per reader rather than per mail provider address. A legacy link resolves to the same reader as
/// a current one. Links that cannot be opened, or whose reader is not in that workspace, have no
/// owner.
pub(crate) async fn link_owner(token: &str) -> laravel::Result<Option<String>> {
    let Ok(claims) = open_link(token) else {
        return Ok(None);
    };
    laravel::db::transaction(async move |tx| {
        let row = match claims {
            Claims::Current(grant) => tx
                .query("SELECT workspace_id,id AS subscriber_id FROM newsletter_subscribers WHERE workspace_id=$1 AND id=$2")
                .bind(grant.workspace)
                .bind(grant.subscriber)
                .select_one()
                .await?,
            Claims::Legacy { workspace, subscriber, .. } => tx
                .query("SELECT workspace_id,subscriber_id FROM newsletter_legacy_unsubscribe WHERE legacy_workspace=$1 AND legacy_subscriber=$2")
                .bind(workspace)
                .bind(subscriber)
                .select_one()
                .await?,
        };
        let Some(row) = row else { return Ok(None) };
        let workspace: uuid::Uuid = row.try_get("workspace_id")?;
        let subscriber: uuid::Uuid = row.try_get("subscriber_id")?;
        Ok(Some(format!("{workspace}:{subscriber}")))
    })
    .await
}

pub fn link_token(workspace: uuid::Uuid, subscriber: uuid::Uuid, consent_generation: i64) -> laravel::Result<String> {
    seal(Grant {
        workspace,
        subscriber,
        expires_at: laravel::now().timestamp().as_second() + LINK_TTL_SECONDS,
        consent_generation,
        purpose: GrantPurpose::Delivery,
    })
}

fn seal(grant: Grant) -> laravel::Result<String> {
    Ok(URL_SAFE_NO_PAD.encode(laravel::crypt::encrypt(grant)?))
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

// Legacy ids map to the original tenant/subscriber pair, never directly to an address.
async fn resolved_grant(tx: &mut laravel::db::Transaction<'_>, claims: Claims) -> laravel::Result<Option<Grant>> {
    match claims {
        Claims::Current(grant) => Ok(Some(grant)),
        Claims::Legacy {
            workspace,
            subscriber,
            expires_at,
        } => {
            let row = tx
                .query(
                    "SELECT workspace_id,subscriber_id FROM newsletter_legacy_unsubscribe
                                WHERE legacy_workspace=$1 AND legacy_subscriber=$2",
                )
                .bind(workspace)
                .bind(subscriber)
                .select_one()
                .await?;
            let Some(row) = row else { return Ok(None) };
            Ok(Some(Grant {
                workspace: row.try_get("workspace_id")?,
                subscriber: row.try_get("subscriber_id")?,
                expires_at,
                consent_generation: 0,
                purpose: GrantPurpose::Delivery,
            }))
        }
    }
}

/// The human page never changes consent. An unexpired delivery link (including a legacy link)
/// can display a short-lived, explicitly human confirmation for the current cycle. That capability
/// never refreshes itself and does not outlive the original link.
pub(crate) async fn confirmation_link(token: &str) -> laravel::Result<(Option<String>, bool)> {
    let claims = match open_link(token) {
        Ok(claims) => claims,
        Err(LinkState::Expired) => return Ok((None, true)),
        Err(_) => return Ok((None, false)),
    };
    let token = token.to_owned();
    laravel::db::transaction(async move |tx| {
        let Some(grant) = resolved_grant(tx, claims).await? else {
            return Ok((None, false));
        };
        let row = tx
            .query("SELECT consent_generation FROM newsletter_subscribers WHERE workspace_id=$1 AND id=$2")
            .bind(grant.workspace)
            .bind(grant.subscriber)
            .select_one()
            .await?;
        let Some(row) = row else { return Ok((None, false)) };
        let generation: i64 = row.try_get("consent_generation")?;
        if grant.expires_at <= laravel::now().timestamp().as_second() {
            return Ok((None, true));
        }
        if grant.purpose == GrantPurpose::Confirmation {
            return Ok(((generation == grant.consent_generation).then_some(token), false));
        }
        let expires_at = grant
            .expires_at
            .min(laravel::now().timestamp().as_second() + CONFIRMATION_TTL_SECONDS);
        let confirmation = seal(Grant {
            consent_generation: generation,
            expires_at,
            purpose: GrantPurpose::Confirmation,
            ..grant
        })?;
        Ok((Some(confirmation), false))
    })
    .await
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ApplyOutcome {
    Unsubscribed,
    Stale,
}

pub(crate) async fn apply(token: &str, one_click: bool) -> laravel::Result<ApplyOutcome> {
    let claims = open_link(token).map_err(|_| laravel::abort(404))?;
    laravel::db::transaction(async move |tx| {
        let grant = resolved_grant(tx, claims).await?.ok_or_else(|| laravel::abort(404))?;
        if one_click && grant.purpose != GrantPurpose::Delivery {
            return Err(laravel::abort(404));
        }
        let subscriber = tx.query("SELECT status,consent_generation FROM newsletter_subscribers WHERE workspace_id=$1 AND id=$2 FOR UPDATE")
            .bind(grant.workspace).bind(grant.subscriber)
            .select_one().await?.ok_or_else(||laravel::abort(404))?;
        // The link must still be valid when the locked mutation is authorized.
        if grant.expires_at <= laravel::now().timestamp().as_second() {
            return Err(laravel::abort(404));
        }
        // Both the generation check and the write are protected by the same subscriber row lock
        // as a new signup. A delayed or concurrent old mailbox POST cannot stop a later consent.
        if subscriber.try_get::<i64>("consent_generation")? != grant.consent_generation {
            return Ok(ApplyOutcome::Stale);
        }
        // Mail clients may post the same link again; a repeat changes nothing and reports success.
        if subscriber.try_get::<String>("status")? == "unsubscribed" {
            return Ok(ApplyOutcome::Unsubscribed);
        }
        tx.query("UPDATE newsletter_subscribers SET status='unsubscribed',unsubscribed_at=COALESCE(unsubscribed_at,$1),confirmation_digest=NULL,confirmation_expires=NULL WHERE workspace_id=$2 AND id=$3")
            .bind(laravel::now().timestamp().as_second()).bind(grant.workspace).bind(grant.subscriber)
            .statement().await?;
        crate::outbox::enqueue(tx,&super::Changed{workspace_id:grant.workspace,action:"subscriber_unsubscribed"}).await?;
        Ok(ApplyOutcome::Unsubscribed)
    }).await
}
