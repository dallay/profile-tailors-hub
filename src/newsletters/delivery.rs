use laravel::db;

use super::ports::{DeliveryMode, MailError, Mailer, OutboundMessage};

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
                "SELECT d.campaign_id,d.subscriber_id,c.workspace_id,c.subject,c.body,s.email,s.status,w.archived_at
            FROM newsletter_deliveries d JOIN newsletter_campaigns c ON c.id=d.campaign_id
            JOIN newsletter_subscribers s ON s.id=d.subscriber_id JOIN workspaces w ON w.id=c.workspace_id
            WHERE d.state='pending' ORDER BY d.campaign_id,d.subscriber_id LIMIT 1 FOR UPDATE OF d,s,w SKIP LOCKED",
            )
            .select_one()
            .await?;
        let Some(row) = row else { return Ok(None) };
        let campaign: u64 = row.try_get("campaign_id")?;
        let subscriber: u64 = row.try_get("subscriber_id")?;
        let workspace: u64 = row.try_get("workspace_id")?;
        let email: String = row.try_get("email")?;
        let allowed = row.try_get::<String>("status")? == "subscribed" && row.try_get::<Option<i64>>("archived_at")?.is_none()
            && tx.query("SELECT 1 FROM newsletter_provider_suppressions WHERE workspace_id=$1 AND subscriber_id=$2").bind(row.try_get::<u64>("workspace_id")?).bind(subscriber).select_one().await?.is_none()
            && tx.query("SELECT 1 FROM newsletter_global_suppressions WHERE email=$1").bind(&email).select_one().await?.is_none();
        let mut bytes=[0u8;16];
        getrandom::fill(&mut bytes).map_err(|_|laravel::abort(500))?;
        let reference=bytes.iter().map(|b|format!("{b:02x}")).collect::<String>();
        let message = if allowed {
            let token = super::unsubscribe::link_token(workspace, subscriber)?;
            let base = laravel::config().app.url.trim_end_matches('/').to_owned();
            let link = format!("{base}/newsletters/unsubscribe/{token}");
            let content: String = row.try_get("body")?;
            Some(OutboundMessage {
                recipient: email,
                subject: row.try_get("subject")?,
                text: format!("{content}\n\nUnsubscribe: {link}"),
                headers: vec![("List-Unsubscribe".to_owned(), format!("<{link}>"))],
                tags: vec![("newsletter_delivery".to_owned(), reference.clone())],
            })
        } else {
            None
        };
        tx.query("UPDATE newsletter_deliveries SET state=$1,claimed_at=$2,provider_ref=$5 WHERE campaign_id=$3 AND subscriber_id=$4")
            .bind(if allowed { "sending" } else { "suppressed" })
            .bind(now)
            .bind(campaign)
            .bind(subscriber)
            .bind(&reference)
            .statement()
            .await?;
        Ok(Some((campaign, subscriber, reference, message)))
    })
    .await?;
    let Some((campaign, subscriber, reference, message)) = claim else {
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
            let state = match error {
                MailError::Rejected => "failed",
                MailError::Ambiguous => "uncertain",
            };
            db::transaction(async move |tx| {
                tx.query("UPDATE newsletter_deliveries SET state=$1 WHERE campaign_id=$2 AND subscriber_id=$3 AND provider_ref=$4 AND state='sending'")
                    .bind(state)
                    .bind(campaign)
                    .bind(subscriber)
                    .bind(reference)
                    .statement()
                    .await?;
                Ok(())
            })
            .await?;
        }
    }
    Ok(true)
}
