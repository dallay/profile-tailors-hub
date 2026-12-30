use laravel::db::{self, FromRow, Transaction};

use super::ports::{DeliveryMode, MailError, Mailer, OutboundMessage};

const MAX_DELIVERY_ATTEMPTS: i32 = 5;
const BASE_RETRY_SECONDS: i64 = 30;
const MAX_BACKOFF_SECONDS: i64 = 3600;
const STALE_CLAIM_SECONDS: i64 = 300;
const STALE_SWEEP_BATCH: i64 = 100;
// About five seconds of row/address-contention waiting (excluding DB round-trip time).
// Do not consume the existing five-attempt provider retry budget on local contention.
const FINAL_GATE_ATTEMPTS: usize = 50;
const FINAL_GATE_WAIT: std::time::Duration = std::time::Duration::from_millis(100);

struct Claim {
    campaign: uuid::Uuid,
    subscriber: uuid::Uuid,
    reference: String,
    attempt: i32,
    consent_generation: i64,
    sender_domain: Option<uuid::Uuid>,
    recipient_encrypted: String,
    message: OutboundMessage,
}

enum FinalGate {
    Send,
    Stop,
    Contended,
}

/// Release an attempt that did not cross the final gate. No transport invocation was possible,
/// so it must not consume a provider retry. Never touch a replaced or already reconciled claim.
async fn defer_unsent(tx: &mut Transaction<'_>, claim: &Claim, retry_at: Option<i64>) -> laravel::Result<()> {
    tx.query("SET LOCAL lock_timeout='250ms'").statement().await?;
    // The final bounded release must not itself block on an independently locked delivery row.
    let locked = tx.query("SELECT 1 FROM newsletter_deliveries WHERE campaign_id=$1 AND subscriber_id=$2 AND provider_ref=$3 AND pre_io_claim_ref=$3 AND attempts=$4 AND state='sending' AND provider_outcome IS NULL AND provider_message_id IS NULL FOR UPDATE SKIP LOCKED")
        .bind(claim.campaign).bind(claim.subscriber).bind(&claim.reference).bind(claim.attempt).select_one().await?;
    if locked.is_none() {
        if still_owned(tx, claim).await? {
            return Err(laravel::Error::msg(
                "final delivery authorization contention prevented releasing an unsent claim",
            ));
        }
        return Ok(());
    }
    tx.query("UPDATE newsletter_deliveries SET state='pending',attempts=attempts-1,claimed_at=NULL,provider_ref=NULL,pre_io_claim_ref=NULL,retry_at=$1 WHERE campaign_id=$2 AND subscriber_id=$3 AND provider_ref=$4 AND pre_io_claim_ref=$4 AND attempts=$5 AND state='sending' AND provider_outcome IS NULL AND provider_message_id IS NULL")
        .bind(retry_at).bind(claim.campaign).bind(claim.subscriber).bind(&claim.reference).bind(claim.attempt).statement().await?;
    Ok(())
}

async fn still_owned(tx: &mut Transaction<'_>, claim: &Claim) -> laravel::Result<bool> {
    Ok(tx.query("SELECT 1 FROM newsletter_deliveries WHERE campaign_id=$1 AND subscriber_id=$2 AND provider_ref=$3 AND pre_io_claim_ref=$3 AND attempts=$4 AND state='sending' AND provider_outcome IS NULL AND provider_message_id IS NULL")
        .bind(claim.campaign).bind(claim.subscriber).bind(&claim.reference).bind(claim.attempt).select_one().await?.is_some())
}

async fn stop_unsent(tx: &mut Transaction<'_>, claim: &Claim, state: &str) -> laravel::Result<FinalGate> {
    tx.query("UPDATE newsletter_deliveries SET state=$1,pre_io_claim_ref=NULL WHERE campaign_id=$2 AND subscriber_id=$3 AND provider_ref=$4 AND pre_io_claim_ref=$4 AND attempts=$5 AND state='sending' AND provider_outcome IS NULL AND provider_message_id IS NULL")
        .bind(state).bind(claim.campaign).bind(claim.subscriber).bind(&claim.reference).bind(claim.attempt).statement().await?;
    Ok(FinalGate::Stop)
}

async fn final_gate(tx: &mut Transaction<'_>, claim: &Claim) -> laravel::Result<FinalGate> {
    // SKIP LOCKED avoids row waits; this also caps relation-level waits (e.g. concurrent DDL).
    tx.query("SET LOCAL lock_timeout='250ms'").statement().await?;
    // Suppression webhooks take the same address lock. Owner actions may already hold a
    // workspace lock before acquiring it, so do not wait on any row while holding this lock.
    let address_locked = tx
        .query("SELECT pg_try_advisory_xact_lock(hashtextextended('newsletter-address:' || $1,0))")
        .bind(&claim.message.recipient)
        .scalar::<bool>()
        .await?
        .unwrap_or(false);
    if !address_locked {
        return Ok(FinalGate::Contended);
    }
    let locked = tx.query("SELECT 1 FROM newsletter_deliveries d JOIN newsletter_campaigns c ON c.id=d.campaign_id JOIN newsletter_subscribers s ON s.id=d.subscriber_id JOIN workspaces w ON w.id=c.workspace_id WHERE d.campaign_id=$1 AND d.subscriber_id=$2 AND d.provider_ref=$3 AND d.pre_io_claim_ref=$3 AND d.attempts=$4 AND d.state='sending' AND d.provider_outcome IS NULL AND d.provider_message_id IS NULL FOR UPDATE OF d,c,s SKIP LOCKED FOR SHARE OF w SKIP LOCKED")
        .bind(claim.campaign).bind(claim.subscriber).bind(&claim.reference).bind(claim.attempt).select_one().await?;
    if locked.is_none() {
        // A skipped row is not a revoked consent. Retry outside the transaction if the same
        // claim still exists, but do not touch anyone else's claim or an uncertain receipt.
        let owned = still_owned(tx, claim).await?;
        return Ok(if owned { FinalGate::Contended } else { FinalGate::Stop });
    }
    // Read a fresh snapshot after locking the mutable rows. Workspace locks serialize sender
    // and domain changes; the address lock serializes suppression changes. The subscriber
    // lock serializes consent changes, including manual unsubscribe without the address lock.
    let row = tx.query("SELECT c.workspace_id,c.publication_id,c.state AS campaign_state,c.is_automation,d.publication_id AS delivery_publication_id,s.workspace_id AS subscriber_workspace_id,s.publication_id AS subscriber_publication_id,s.email,s.status,s.consent_generation,w.archived_at,
        CASE WHEN c.confirmed_at IS NULL THEN ps.from_name ELSE c.sender_from_name END AS from_name,
        CASE WHEN c.confirmed_at IS NULL THEN ps.from_email ELSE c.sender_from_email END AS from_email,
        COALESCE(ps.domain_id,c.sender_domain_id) AS sender_domain_id,dom.status AS sender_domain_status,
        EXISTS(SELECT 1 FROM newsletter_global_suppressions g WHERE g.email=s.email) AS globally_suppressed,
        EXISTS(SELECT 1 FROM newsletter_provider_suppressions p WHERE p.workspace_id=s.workspace_id AND p.subscriber_id=s.id) AS locally_suppressed
        FROM newsletter_deliveries d JOIN newsletter_campaigns c ON c.id=d.campaign_id
        JOIN newsletter_subscribers s ON s.id=d.subscriber_id JOIN workspaces w ON w.id=c.workspace_id
        LEFT JOIN newsletter_publication_senders ps ON ps.publication_id=c.publication_id AND ps.workspace_id=c.workspace_id AND c.confirmed_at IS NULL
        LEFT JOIN newsletter_domains dom ON dom.id=COALESCE(ps.domain_id,c.sender_domain_id) AND dom.workspace_id=c.workspace_id
        WHERE d.campaign_id=$1 AND d.subscriber_id=$2")
        .bind(claim.campaign).bind(claim.subscriber).select_one().await?.ok_or_else(||laravel::abort(409))?;
    let message = &claim.message;
    let allowed = row.try_get::<uuid::Uuid>("workspace_id")? == message.workspace_id
        && row.try_get::<uuid::Uuid>("subscriber_workspace_id")? == message.workspace_id
        && row.try_get::<uuid::Uuid>("publication_id")? == message.publication_id
        && row.try_get::<uuid::Uuid>("delivery_publication_id")? == message.publication_id
        && row.try_get::<uuid::Uuid>("subscriber_publication_id")? == message.publication_id
        && row.try_get::<String>("email")? == message.recipient
        && row.try_get::<String>("status")? == "subscribed"
        && row.try_get::<i64>("consent_generation")? == claim.consent_generation
        && row.try_get::<Option<i64>>("archived_at")?.is_none()
        && !row.try_get::<bool>("globally_suppressed")?
        && !row.try_get::<bool>("locally_suppressed")?;
    if !allowed || row.try_get::<String>("campaign_state")? != "queued" {
        return stop_unsent(tx, claim, "suppressed").await;
    }
    if row.try_get::<Option<String>>("from_name")? != message.from_name
        || row.try_get::<Option<String>>("from_email")? != message.from_email
        || row.try_get::<Option<uuid::Uuid>>("sender_domain_id")? != claim.sender_domain
        || (message.from_email.is_some()
            && row.try_get::<Option<String>>("sender_domain_status")?.as_deref() != Some("verified"))
    {
        return stop_unsent(tx, claim, "failed").await;
    }
    if row.try_get::<bool>("is_automation")? {
        // A workflow run can change independently of the workspace. Its row and the sequence
        // must be locked through authorization too; preserve pending semantics for a pause.
        let automation = tx.query("SELECT q.status AS sequence_status,r.status AS run_status FROM newsletter_sequence_step_runs sr JOIN newsletter_sequence_runs r ON r.id=sr.run_id JOIN newsletter_sequences q ON q.id=r.sequence_id AND q.publication_id=r.publication_id WHERE sr.campaign_id=$1 AND r.workspace_id=$2 AND r.publication_id=$3 AND r.subscriber_id=$4 FOR UPDATE OF r,q SKIP LOCKED")
            .bind(claim.campaign).bind(message.workspace_id).bind(message.publication_id).bind(claim.subscriber).select_one().await?;
        let active = if let Some(automation) = automation {
            let run_status = automation.try_get::<String>("run_status")?;
            // Cancelled completes the workflow without further steps; failed is terminal for
            // automatic workflow execution. Neither can be resumed by enabling the sequence.
            // In contrast, a live run in a paused sequence can become eligible again.
            match run_status.as_str() {
                "cancelled" => return stop_unsent(tx, claim, "suppressed").await,
                "failed" => return stop_unsent(tx, claim, "failed").await,
                _ => {}
            }
            automation.try_get::<String>("sequence_status")? == "active"
                && matches!(run_status.as_str(), "running" | "waiting" | "completed")
        } else {
            let exists = tx.query("SELECT 1 FROM newsletter_sequence_step_runs sr JOIN newsletter_sequence_runs r ON r.id=sr.run_id JOIN newsletter_sequences q ON q.id=r.sequence_id AND q.publication_id=r.publication_id WHERE sr.campaign_id=$1 AND r.workspace_id=$2 AND r.publication_id=$3 AND r.subscriber_id=$4")
                .bind(claim.campaign).bind(message.workspace_id).bind(message.publication_id).bind(claim.subscriber).select_one().await?.is_some();
            if exists {
                return Ok(FinalGate::Contended);
            }
            return stop_unsent(tx, claim, "suppressed").await;
        };
        if !active {
            defer_unsent(tx, claim, None).await?;
            return Ok(FinalGate::Stop);
        }
    }
    // Only an authorized provider attempt receives a correlation. Never remove correlations
    // from earlier attempts that may already have reached the provider. Refresh the lease now
    // that the attempt is actually going to start, not while waiting for authorization.
    tx.query("INSERT INTO newsletter_delivery_correlations(provider_ref,recipient_encrypted) VALUES($1,$2)")
        .bind(&claim.reference)
        .bind(&claim.recipient_encrypted)
        .statement()
        .await?;
    let leased = tx.query("UPDATE newsletter_deliveries SET claimed_at=$1,pre_io_claim_ref=NULL WHERE campaign_id=$2 AND subscriber_id=$3 AND provider_ref=$4 AND pre_io_claim_ref=$4 AND attempts=$5 AND state='sending' AND provider_outcome IS NULL AND provider_message_id IS NULL")
        .bind(laravel::now().timestamp().as_second()).bind(claim.campaign).bind(claim.subscriber).bind(&claim.reference).bind(claim.attempt).statement().await?.rows_affected();
    if leased != 1 {
        return Err(laravel::Error::msg(
            "final delivery authorization lost its locked claim",
        ));
    }
    Ok(FinalGate::Send)
}

async fn authorize_before_io(claim: &Claim) -> laravel::Result<bool> {
    for _ in 0..FINAL_GATE_ATTEMPTS {
        match db::transaction(async move |tx| final_gate(tx, claim).await).await? {
            FinalGate::Send => return Ok(true),
            FinalGate::Stop => return Ok(false),
            FinalGate::Contended => tokio::time::sleep(FINAL_GATE_WAIT).await,
        }
    }
    // Known no-send; return to pending with bounded backoff. An independently changed claim
    // (including one expired into uncertain) remains untouched by the ownership CAS.
    let retry_at = laravel::now()
        .timestamp()
        .as_second()
        .saturating_add(BASE_RETRY_SECONDS);
    db::transaction(async move |tx| defer_unsent(tx, claim, Some(retry_at)).await).await?;
    Ok(false)
}

fn retry_delay_seconds(attempt: i32, retry_after_seconds: Option<i64>) -> i64 {
    let exponent = attempt.saturating_sub(1).clamp(0, 7) as u32;
    let backoff = BASE_RETRY_SECONDS
        .saturating_mul(1_i64 << exponent)
        .min(MAX_BACKOFF_SECONDS);
    retry_after_seconds.unwrap_or_default().max(backoff)
}

#[derive(FromRow, serde::Serialize)]
struct ExpiredClaim {
    campaign_id: uuid::Uuid,
    subscriber_id: uuid::Uuid,
    provider_ref: Option<String>,
    pre_io_claim_ref: Option<String>,
    claimed_at: i64,
    attempts: i32,
}

async fn sweep_expired_claims(now: i64) -> laravel::Result<()> {
    let cutoff = now.saturating_sub(STALE_CLAIM_SECONDS);
    db::transaction(async move |tx| {
        tx.query("SET LOCAL lock_timeout='250ms'").statement().await?;
        // Bound both row locks and work; an independently locked claim can wait for the next sweep.
        let locked: Vec<ExpiredClaim> = tx.query("SELECT campaign_id,subscriber_id,provider_ref,pre_io_claim_ref,claimed_at,attempts FROM newsletter_deliveries WHERE state='sending' AND claimed_at<$1 ORDER BY campaign_id,subscriber_id LIMIT $2 FOR UPDATE SKIP LOCKED")
            .bind(cutoff).bind(STALE_SWEEP_BATCH).select_as().await?;
        if locked.is_empty() {
            return Ok(());
        }
        // Fresh snapshot under the same row locks: proof must be explicitly bound to this exact
        // attempt, never inferred from an absent correlation alone. A gate that won the lock
        // first refreshed the lease and cleared the marker atomically with its correlation.
        let candidates = serde_json::to_string(&locked).map_err(laravel::Error::from)?;
        tx.query("WITH locked AS (
            SELECT * FROM jsonb_to_recordset($1::text::jsonb) AS x(campaign_id uuid,subscriber_id uuid,provider_ref text,pre_io_claim_ref text,claimed_at bigint,attempts integer)
        ), expired AS MATERIALIZED (
            SELECT d.campaign_id,d.subscriber_id,
                (d.provider_ref IS NOT NULL AND d.pre_io_claim_ref IS NOT NULL AND d.pre_io_claim_ref=d.provider_ref AND d.attempts>0
                 AND d.provider_message_id IS NULL AND d.provider_outcome IS NULL
                 AND d.reconciliation_cursor IS NULL AND d.reconciliation_cursor_history='' AND d.reconciliation_match IS NULL
                 AND NOT d.reconciliation_ambiguous AND NOT d.reconciliation_complete AND d.reconciliation_checked_at IS NULL
                 AND NOT EXISTS(SELECT 1 FROM newsletter_delivery_correlations c WHERE c.provider_ref=d.provider_ref)) AS unsent
            FROM newsletter_deliveries d JOIN locked l ON d.campaign_id=l.campaign_id AND d.subscriber_id=l.subscriber_id
            WHERE d.state='sending' AND d.claimed_at<$2 AND d.claimed_at=l.claimed_at AND d.attempts=l.attempts
              AND d.provider_ref IS NOT DISTINCT FROM l.provider_ref AND d.pre_io_claim_ref IS NOT DISTINCT FROM l.pre_io_claim_ref
        )
        UPDATE newsletter_deliveries d SET state=CASE WHEN e.unsent THEN 'pending' ELSE 'uncertain' END,
            attempts=CASE WHEN e.unsent THEN d.attempts-1 ELSE d.attempts END,
            provider_ref=CASE WHEN e.unsent THEN NULL ELSE d.provider_ref END,
            claimed_at=CASE WHEN e.unsent THEN NULL ELSE d.claimed_at END,
            retry_at=CASE WHEN e.unsent THEN $3 ELSE d.retry_at END,
            pre_io_claim_ref=NULL
        FROM expired e WHERE d.campaign_id=e.campaign_id AND d.subscriber_id=e.subscriber_id")
            .bind(candidates).bind(cutoff).bind(now.saturating_add(BASE_RETRY_SECONDS)).statement().await?;
        Ok(())
    }).await
}

pub async fn dispatch_with(mailer: &impl Mailer) -> laravel::Result<()> {
    sweep_expired_claims(laravel::now().timestamp().as_second()).await?;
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
                        COALESCE(ps.domain_id,c.sender_domain_id) AS sender_domain_id,dom.status AS sender_domain_status,s.email,s.status,s.consent_generation,w.archived_at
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
            ORDER BY d.campaign_id,d.subscriber_id LIMIT 1 FOR UPDATE OF d,s SKIP LOCKED FOR SHARE OF w SKIP LOCKED",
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
        // Prepare everything that can fail before claiming, but persist the correlation only
        // at the final authorization boundary, when this attempt can actually reach the mailer.
        let prepared = message.map(|message| -> laravel::Result<Claim> {
            Ok(Claim { campaign, subscriber, reference: reference.clone(), attempt,
                consent_generation: row.try_get("consent_generation")?, sender_domain: row.try_get("sender_domain_id")?,
                recipient_encrypted: laravel::crypt::encrypt(email)?, message })
        }).transpose()?;
        tx.query("UPDATE newsletter_deliveries SET state=$1,claimed_at=$2,provider_ref=$5,attempts=$6,retry_at=NULL,pre_io_claim_ref=CASE WHEN $1='sending' THEN $5 ELSE NULL END WHERE campaign_id=$3 AND subscriber_id=$4")
            .bind(if allowed { "sending" } else if subscriber_allowed { "failed" } else { "suppressed" })
            .bind(now)
            .bind(campaign)
            .bind(subscriber)
            .bind(&reference)
            .bind(attempt)
            .statement()
            .await?;
        Ok(Some(prepared))
    })
    .await?;
    let Some(claim) = claim else {
        return Ok(false);
    };
    let Some(claim) = claim else {
        return Ok(true);
    };
    if !authorize_before_io(&claim).await? {
        return Ok(true);
    }
    // The final authorization transaction has committed. Revocations committed before that
    // boundary prevented I/O. Once authorized, delivery is in-flight and cannot be recalled;
    // do not hold database locks across an external provider invocation.
    let Claim {
        campaign,
        subscriber,
        reference,
        attempt,
        message,
        ..
    } = claim;
    match mailer.deliver(message, DeliveryMode::Immediate).await {
        Ok(receipt) => {
            db::transaction(async move |tx| {
                tx.query("UPDATE newsletter_deliveries SET state='sent',provider_message_id=COALESCE(provider_message_id,$1),pre_io_claim_ref=NULL WHERE campaign_id=$2 AND subscriber_id=$3 AND provider_ref=$4 AND state IN ('sending','uncertain') AND provider_outcome IS NULL")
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
                tx.query("UPDATE newsletter_deliveries SET state=$1,retry_at=$2,pre_io_claim_ref=NULL WHERE campaign_id=$3 AND subscriber_id=$4 AND provider_ref=$5 AND state IN ('sending','uncertain') AND provider_outcome IS NULL")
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
