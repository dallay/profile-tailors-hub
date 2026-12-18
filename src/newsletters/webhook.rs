use laravel::{db, db::FromRow, db::Transaction};

use super::ports::DeliveryEvent;

#[derive(FromRow)]
struct SuppressedWorkspace {
    workspace_id: u64,
}

fn outcome_rank(value: &str) -> u8 {
    match value {
        "complained" => 5,
        "bounced" => 4,
        "delivered" => 3,
        "bounced_temporary" | "bounced_undetermined" | "bounced_unknown" => 2,
        "sent" => 1,
        _ => 0,
    }
}

async fn suppress_address(tx: &mut Transaction<'_>, email: &str, outcome: &str) -> laravel::Result<()> {
    let now = laravel::now().timestamp().as_second();
    tx.query("INSERT INTO newsletter_global_suppressions(email,reason,created_at) VALUES($1,$2,$3) ON CONFLICT(email) DO UPDATE SET reason=CASE WHEN newsletter_global_suppressions.reason='complained' THEN 'complained' ELSE excluded.reason END")
        .bind(email)
        .bind(outcome)
        .bind(now)
        .statement()
        .await?;
    tx.query("UPDATE newsletter_subscribers SET status='unsubscribed',unsubscribed_at=COALESCE(unsubscribed_at,$1),confirmation_digest=NULL,confirmation_expires=NULL WHERE email=$2")
        .bind(now)
        .bind(email)
        .statement()
        .await?;
    tx.query("INSERT INTO newsletter_provider_suppressions(workspace_id,subscriber_id,reason,created_at) SELECT workspace_id,id,$1,$2 FROM newsletter_subscribers WHERE email=$3 ON CONFLICT(workspace_id,subscriber_id) DO UPDATE SET reason=CASE WHEN newsletter_provider_suppressions.reason='complained' THEN 'complained' ELSE excluded.reason END")
        .bind(outcome)
        .bind(now)
        .bind(email)
        .statement()
        .await?;
    tx.query("UPDATE newsletter_deliveries d SET state='suppressed' FROM newsletter_subscribers s WHERE d.subscriber_id=s.id AND s.email=$1 AND d.state='pending'")
        .bind(email)
        .statement()
        .await?;
    let affected: Vec<SuppressedWorkspace> = tx
        .query("SELECT DISTINCT workspace_id FROM newsletter_subscribers WHERE email=$1 ORDER BY workspace_id")
        .bind(email)
        .select_as()
        .await?;
    for entry in affected {
        crate::outbox::enqueue(
            tx,
            &super::Changed {
                workspace_id: entry.workspace_id,
                action: "newsletter_provider_suppression",
            },
        )
        .await?;
    }
    Ok(())
}

fn recipient_matches(encrypted: &str, email: &str) -> laravel::Result<bool> {
    let recipient: String = laravel::crypt::decrypt(encrypted)?;
    Ok(recipient.eq_ignore_ascii_case(email))
}

pub(crate) async fn process(event: DeliveryEvent) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        let inserted=tx.query("INSERT INTO newsletter_provider_events(event_id,event_type,received_at) VALUES($1,$2,$3) ON CONFLICT(event_id) DO NOTHING RETURNING event_id")
            .bind(&event.event_id).bind(event.outcome.label()).bind(laravel::now().timestamp().as_second()).select_one().await?;
        if inserted.is_none(){return Ok(())}
        let email = event.recipient.trim().to_ascii_lowercase();
        if event.confirmation_message {
            if event.outcome.suppresses() {
                let Some(reference) = event.delivery_reference.as_deref() else {
                    return Ok(());
                };
                let confirmation = tx
                    .query("SELECT recipient_encrypted FROM newsletter_confirmation_messages WHERE provider_ref=$1")
                    .bind(reference)
                    .select_one()
                    .await?;
                let Some(confirmation) = confirmation else {
                    return Ok(());
                };
                if !recipient_matches(&confirmation.try_get::<String>("recipient_encrypted")?, &email)? {
                    return Ok(());
                }
                super::lock_address(tx, &email).await?;
                suppress_address(tx, &email, event.outcome.label()).await?;
            }
            return Ok(());
        }
        let outcome = event.outcome.label();
        if event.outcome.suppresses() {
            super::lock_address(tx, &email).await?;
        }
        if let Some(reference) = event.delivery_reference.as_deref() {
            let conflicting = tx
                .query("SELECT 1 WHERE EXISTS (SELECT 1 FROM newsletter_deliveries WHERE provider_ref=$1 AND provider_message_id IS NOT NULL AND provider_message_id<>$2) OR EXISTS (SELECT 1 FROM newsletter_deliveries WHERE provider_message_id=$2 AND provider_ref IS DISTINCT FROM $1) OR EXISTS (SELECT 1 FROM newsletter_delivery_correlations WHERE provider_ref=$1 AND provider_message_id IS NOT NULL AND provider_message_id<>$2)")
                .bind(reference)
                .bind(&event.message_id)
                .select_one()
                .await?
                .is_some();
            if conflicting {
                return Ok(());
            }
        }
        let row=tx.query("SELECT d.campaign_id,d.subscriber_id,c.workspace_id,d.provider_ref,d.provider_message_id,d.provider_outcome,s.email FROM newsletter_deliveries d JOIN newsletter_campaigns c ON c.id=d.campaign_id JOIN newsletter_subscribers s ON s.id=d.subscriber_id WHERE (d.provider_ref=$1 OR d.provider_message_id=$2) FOR UPDATE OF d,s")
            .bind(event.delivery_reference.as_deref()).bind(&event.message_id).select_one().await?;
        let Some(row) = row else {
            if event.outcome.suppresses() {
                let Some(reference) = event.delivery_reference.as_deref() else {
                    return Ok(());
                };
                let correlation = tx
                    .query("SELECT recipient_encrypted,provider_message_id,provider_outcome FROM newsletter_delivery_correlations WHERE provider_ref=$1 FOR UPDATE")
                    .bind(reference)
                    .select_one()
                    .await?;
                let Some(correlation) = correlation else {
                    return Ok(());
                };
                if !recipient_matches(&correlation.try_get::<String>("recipient_encrypted")?, &email)? {
                    return Ok(());
                }
                let current_message: Option<String> = correlation.try_get("provider_message_id")?;
                if current_message.as_deref().is_some_and(|id| id != event.message_id) {
                    return Ok(());
                }
                let current_outcome: String = correlation.try_get("provider_outcome")?;
                if outcome_rank(&current_outcome) < event.outcome.rank() {
                    tx.query("UPDATE newsletter_delivery_correlations SET provider_message_id=COALESCE(provider_message_id,$1),provider_outcome=$2 WHERE provider_ref=$3")
                        .bind(&event.message_id)
                        .bind(outcome)
                        .bind(reference)
                        .statement()
                        .await?;
                    suppress_address(tx, &email, outcome).await?;
                }
            }
            return Ok(());
        };
        let stored_reference: Option<String> = row.try_get("provider_ref")?;
        let existing: Option<String> = row.try_get("provider_message_id")?;
        let stored_email: String = row.try_get("email")?;
        if event
            .delivery_reference
            .as_deref()
            .is_some_and(|reference| stored_reference.as_deref() != Some(reference))
            || existing.as_deref().is_some_and(|id| id != event.message_id)
            || !stored_email.eq_ignore_ascii_case(event.recipient.trim())
        {
            return Ok(());
        }
        let subscriber: u64 = row.try_get("subscriber_id")?;
        let campaign: u64 = row.try_get("campaign_id")?;
        let current: Option<String> = row.try_get("provider_outcome")?;
        let outcome_advanced = outcome_rank(current.as_deref().unwrap_or("")) < event.outcome.rank();
        if outcome_advanced {
            tx.query("UPDATE newsletter_deliveries SET provider_message_id=$1,provider_outcome=$2,state=$3 WHERE campaign_id=$4 AND subscriber_id=$5")
                .bind(&event.message_id).bind(outcome).bind(event.outcome.state()).bind(campaign).bind(subscriber).statement().await?;
            if let Some(reference) = stored_reference.as_deref() {
                tx.query("UPDATE newsletter_delivery_correlations SET provider_message_id=COALESCE(provider_message_id,$1),provider_outcome=$2 WHERE provider_ref=$3")
                    .bind(&event.message_id)
                    .bind(outcome)
                    .bind(reference)
                    .statement()
                    .await?;
            }
        }
        if event.outcome.suppresses() && outcome_advanced {
            suppress_address(tx, &email, outcome).await?;
        }
        Ok(())
    }).await
}
