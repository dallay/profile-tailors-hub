use laravel::db;

use super::ports::{DeliveryMode, MailError, Mailer, OutboundMessage};

const MAX_DELIVERY_ATTEMPTS: i32 = 5;
const BASE_RETRY_SECONDS: i64 = 30;
const MAX_BACKOFF_SECONDS: i64 = 3600;

fn retry_delay_seconds(attempt: i32, retry_after_seconds: Option<i64>) -> i64 {
    let exponent = attempt.saturating_sub(1).clamp(0, 7) as u32;
    let backoff = BASE_RETRY_SECONDS
        .saturating_mul(1_i64 << exponent)
        .min(MAX_BACKOFF_SECONDS);
    retry_after_seconds.unwrap_or_default().max(backoff)
}

pub async fn dispatch_with(mailer: &impl Mailer) -> laravel::Result<()> {
    let now = laravel::now().timestamp().as_second();
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_deliveries SET state='uncertain' WHERE state='sending' AND claimed_at<$1")
            .bind(now - 300)
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    for _ in 0..100 {
        if !deliver_one_with(mailer).await? {
            break;
        }
    }
    Ok(())
}

pub async fn deliver_one_with(mailer: &impl Mailer) -> laravel::Result<bool> {
    let now = laravel::now().timestamp().as_second();
    let claim = db::transaction(async move |tx| {
        let row = tx
            .query(
                "SELECT d.campaign_id,d.subscriber_id,d.attempts,c.workspace_id,c.publication_id,c.subject,c.body,
                        CASE WHEN c.confirmed_at IS NULL THEN ps.from_name ELSE c.sender_from_name END AS from_name,
                        CASE WHEN c.confirmed_at IS NULL THEN ps.from_email ELSE c.sender_from_email END AS from_email,
                        dom.status AS sender_domain_status,s.email,s.status,s.consent_generation,w.archived_at
            FROM newsletter_deliveries d JOIN newsletter_campaigns c ON c.id=d.campaign_id
            JOIN newsletter_subscribers s ON s.id=d.subscriber_id JOIN workspaces w ON w.id=c.workspace_id
            -- A confirmed issue goes out from the sender recorded at confirmation; others read the live one.
            LEFT JOIN newsletter_publication_senders ps ON ps.publication_id=c.publication_id AND ps.workspace_id=c.workspace_id AND c.confirmed_at IS NULL
            LEFT JOIN newsletter_domains dom ON dom.id=COALESCE(ps.domain_id,c.sender_domain_id) AND dom.workspace_id=c.workspace_id
            WHERE d.state='pending' AND (d.retry_at IS NULL OR d.retry_at<=$1)
              AND (c.is_automation=false OR EXISTS (
                SELECT 1 FROM newsletter_sequence_step_runs sr
                JOIN newsletter_sequence_runs r ON r.id=sr.run_id
                JOIN newsletter_sequences q ON q.id=r.sequence_id AND q.publication_id=r.publication_id
                WHERE sr.campaign_id=c.id AND q.status='active' AND r.status IN ('running','waiting','completed')
              ))
            ORDER BY d.campaign_id,d.subscriber_id LIMIT 1 FOR UPDATE OF d,s,w SKIP LOCKED",
            )
            .bind(now)
            .select_one()
            .await?;
        let Some(row) = row else { return Ok(None) };
        let campaign: uuid::Uuid = row.try_get("campaign_id")?;
        let subscriber: uuid::Uuid = row.try_get("subscriber_id")?;
        let attempt: i32 = row.try_get::<i32>("attempts")? + 1;
        let workspace: uuid::Uuid = row.try_get("workspace_id")?;
        let publication: uuid::Uuid = row.try_get("publication_id")?;
        let email: String = row.try_get("email")?;
        let subscriber_allowed = row.try_get::<String>("status")? == "subscribed" && row.try_get::<Option<i64>>("archived_at")?.is_none()
            && tx.query("SELECT 1 FROM newsletter_provider_suppressions WHERE workspace_id=$1 AND subscriber_id=$2").bind(row.try_get::<uuid::Uuid>("workspace_id")?).bind(subscriber).select_one().await?.is_none()
            && tx.query("SELECT 1 FROM newsletter_global_suppressions WHERE email=$1").bind(&email).select_one().await?.is_none();
        let from_name: Option<String> = row.try_get("from_name")?;
        let from_email: Option<String> = row.try_get("from_email")?;
        let sender_domain_status: Option<String> = row.try_get("sender_domain_status")?;
        let sender_domain_verified = from_email.is_none() || sender_domain_status.as_deref() == Some("verified");
        let allowed = subscriber_allowed && sender_domain_verified;
        let mut bytes=[0u8;16];
        getrandom::fill(&mut bytes).map_err(|_|laravel::abort(500))?;
        let reference=bytes.iter().map(|b|format!("{b:02x}")).collect::<String>();
        let message = if allowed {
            let token = super::unsubscribe::link_token(workspace, subscriber, row.try_get("consent_generation")?)?;
            let base = laravel::config().app.url.trim_end_matches('/').to_owned();
            let link = format!("{base}/newsletters/unsubscribe/{token}");
            let content: String = row.try_get("body")?;
            Some(OutboundMessage {
                workspace_id: workspace,
                publication_id: publication,
                idempotency_key: format!("newsletter-delivery-{campaign}-{subscriber}"),
                from_name,
                from_email,
                sender_domain_verified,
                recipient: email.clone(),
                subject: row.try_get("subject")?,
                text: format!("{content}\n\nUnsubscribe: {link}"),
                headers: super::unsubscribe::headers(&link),
                tags: vec![("newsletter_delivery".to_owned(), reference.clone())],
            })
        } else {
            None
        };
        if allowed {
            tx.query("INSERT INTO newsletter_delivery_correlations(provider_ref,recipient_encrypted) VALUES($1,$2)")
                .bind(&reference)
                .bind(laravel::crypt::encrypt(email)?)
                .statement()
                .await?;
        }
        tx.query("UPDATE newsletter_deliveries SET state=$1,claimed_at=$2,provider_ref=$5,attempts=$6,retry_at=NULL WHERE campaign_id=$3 AND subscriber_id=$4")
            .bind(if allowed { "sending" } else if subscriber_allowed { "failed" } else { "suppressed" })
            .bind(now)
            .bind(campaign)
            .bind(subscriber)
            .bind(&reference)
            .bind(attempt)
            .statement()
            .await?;
        Ok(Some((campaign, subscriber, reference, attempt, message)))
    })
    .await?;
    let Some((campaign, subscriber, reference, attempt, message)) = claim else {
        return Ok(false);
    };
    let Some(message) = message else {
        return Ok(true);
    };
    match mailer.deliver(message, DeliveryMode::Immediate).await {
        Ok(receipt) => {
            db::transaction(async move |tx| {
                tx.query("UPDATE newsletter_deliveries SET state='sent',provider_message_id=COALESCE(provider_message_id,$1) WHERE campaign_id=$2 AND subscriber_id=$3 AND provider_ref=$4 AND state IN ('sending','uncertain') AND provider_outcome IS NULL")
                    .bind(receipt.provider_message_id)
                    .bind(campaign)
                    .bind(subscriber)
                    .bind(reference)
                    .statement()
                    .await?;
                Ok(())
            })
            .await?;
        }
        Err(error) => {
            let (state, retry_at) = match error {
                MailError::Rejected => ("failed", None),
                MailError::Ambiguous => ("uncertain", None),
                MailError::RateLimited { retry_after_seconds } if attempt < MAX_DELIVERY_ATTEMPTS => (
                    "pending",
                    Some(
                        laravel::now()
                            .timestamp()
                            .as_second()
                            .saturating_add(retry_delay_seconds(attempt, retry_after_seconds)),
                    ),
                ),
                MailError::RateLimited { .. } => ("failed", None),
            };
            db::transaction(async move |tx| {
                tx.query("UPDATE newsletter_deliveries SET state=$1,retry_at=$2 WHERE campaign_id=$3 AND subscriber_id=$4 AND provider_ref=$5 AND state IN ('sending','uncertain') AND provider_outcome IS NULL")
                    .bind(state)
                    .bind(retry_at)
                    .bind(campaign)
                    .bind(subscriber)
                    .bind(reference)
                    .statement()
                    .await?;
                Ok(())
            }).await?;
        }
    }
    Ok(true)
}
