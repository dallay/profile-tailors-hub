use crate::newsletters::operations::{DeliveryHealth, DispatchMonitor, OperationsReader};
use laravel::db::{self, FromRow};

pub struct PostgresOperations;
#[derive(FromRow)]
struct Row {
    pending: i64,
    sending: i64,
    stale_sending: i64,
    uncertain: i64,
    ambiguous: i64,
    failed: i64,
    suppressed: i64,
    oldest_uncertain_claimed_at: Option<i64>,
    last_started_at: Option<i64>,
    last_succeeded_at: Option<i64>,
    last_failed_at: Option<i64>,
}
impl OperationsReader for PostgresOperations {
    type Error = laravel::Error;
    async fn delivery_health(&self, now: i64) -> laravel::Result<DeliveryHealth> {
        let rows: Vec<Row> = db::transaction(async move |tx| {
            tx.query("SELECT COUNT(*) FILTER (WHERE d.state='pending') AS pending, COUNT(*) FILTER (WHERE d.state='sending') AS sending, COUNT(*) FILTER (WHERE d.state='sending' AND d.claimed_at<$1) AS stale_sending, COUNT(*) FILTER (WHERE d.state='uncertain') AS uncertain, COUNT(*) FILTER (WHERE d.state='uncertain' AND d.reconciliation_ambiguous) AS ambiguous, COUNT(*) FILTER (WHERE d.state='failed') AS failed, COUNT(*) FILTER (WHERE d.state='suppressed') AS suppressed, MIN(d.claimed_at) FILTER (WHERE d.state='uncertain') AS oldest_uncertain_claimed_at, (SELECT last_started_at FROM newsletter_dispatch_monitor WHERE id=1) AS last_started_at, (SELECT last_succeeded_at FROM newsletter_dispatch_monitor WHERE id=1) AS last_succeeded_at, (SELECT last_failed_at FROM newsletter_dispatch_monitor WHERE id=1) AS last_failed_at FROM newsletter_deliveries d")
                .bind(now - 300).select_as().await
        }).await?;
        let row = rows.into_iter().next().ok_or_else(|| laravel::abort(500))?;
        Ok(DeliveryHealth {
            pending: row.pending,
            sending: row.sending,
            stale_sending: row.stale_sending,
            uncertain: row.uncertain,
            ambiguous: row.ambiguous,
            failed: row.failed,
            suppressed: row.suppressed,
            oldest_uncertain_claimed_at: row.oldest_uncertain_claimed_at,
            last_started_at: row.last_started_at,
            last_succeeded_at: row.last_succeeded_at,
            last_failed_at: row.last_failed_at,
        })
    }
}
impl DispatchMonitor for PostgresOperations {
    async fn started(&self, at: i64) {
        if let Err(error) = db::transaction(async move |tx| {
            tx.query("INSERT INTO newsletter_dispatch_monitor(id,last_started_at) VALUES(1,$1) ON CONFLICT(id) DO UPDATE SET last_started_at=GREATEST(newsletter_dispatch_monitor.last_started_at,excluded.last_started_at)").bind(at).statement().await?;
            Ok(())
        }).await { tracing::warn!(%error, "Could not record newsletter dispatch start"); }
    }
    async fn finished(&self, at: i64, succeeded: bool) {
        if let Err(error) = db::transaction(async move |tx| {
            tx.query("INSERT INTO newsletter_dispatch_monitor(id,last_succeeded_at,last_failed_at) VALUES(1,CASE WHEN $2 THEN $1 ELSE NULL END,CASE WHEN $2 THEN NULL ELSE $1 END) ON CONFLICT(id) DO UPDATE SET last_succeeded_at=CASE WHEN $2 THEN GREATEST(newsletter_dispatch_monitor.last_succeeded_at,$1) ELSE newsletter_dispatch_monitor.last_succeeded_at END,last_failed_at=CASE WHEN $2 THEN newsletter_dispatch_monitor.last_failed_at ELSE GREATEST(newsletter_dispatch_monitor.last_failed_at,$1) END").bind(at).bind(succeeded).statement().await?;
            Ok(())
        }).await { tracing::warn!(%error, "Could not record newsletter dispatch completion"); }
    }
}
