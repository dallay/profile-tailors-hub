use crate::newsletters::{
    ports::{DeliveryEvent, ReconciliationItem, ReconciliationStore},
    webhook,
};
use laravel::db::{self, FromRow};

pub struct PostgresReconciliationStore;
#[derive(FromRow)]
struct Row {
    campaign_id: uuid::Uuid,
    subscriber_id: uuid::Uuid,
    email: String,
    provider_ref: Option<String>,
    provider_message_id: Option<String>,
    reconciliation_cursor: Option<String>,
    reconciliation_cursor_history: String,
    reconciliation_match: Option<String>,
    reconciliation_ambiguous: bool,
    reconciliation_complete: bool,
}
impl ReconciliationStore for PostgresReconciliationStore {
    type Error = laravel::Error;
    async fn pending(&self) -> laravel::Result<Vec<ReconciliationItem>> {
        let rows: Vec<Row> = db::transaction(async |tx| {
            tx.query("SELECT d.campaign_id,d.subscriber_id,s.email,d.provider_ref,d.provider_message_id,d.reconciliation_cursor,d.reconciliation_cursor_history,d.reconciliation_match,d.reconciliation_ambiguous,d.reconciliation_complete FROM newsletter_deliveries d JOIN newsletter_subscribers s ON s.id=d.subscriber_id WHERE d.state='uncertain' AND NOT d.reconciliation_ambiguous AND (d.provider_ref IS NOT NULL OR d.provider_message_id IS NOT NULL) ORDER BY d.reconciliation_checked_at NULLS FIRST,d.campaign_id,d.subscriber_id LIMIT 100").select_as().await
        }).await?;
        Ok(rows
            .into_iter()
            .map(|r| ReconciliationItem {
                campaign: r.campaign_id,
                subscriber: r.subscriber_id,
                recipient: r.email,
                reference: r.provider_ref,
                message_id: r.provider_message_id,
                cursor: r.reconciliation_cursor,
                cursor_history: r.reconciliation_cursor_history,
                matched_id: r.reconciliation_match,
                ambiguous: r.reconciliation_ambiguous,
                complete: r.reconciliation_complete,
            })
            .collect())
    }
    async fn advance(&self, before: &ReconciliationItem, after: &ReconciliationItem) -> laravel::Result<bool> {
        let before = before.clone();
        let after = after.clone();
        db::transaction(async move |tx| {
            Ok(tx.query("UPDATE newsletter_deliveries SET reconciliation_cursor=$1,reconciliation_cursor_history=$2,reconciliation_match=$3,reconciliation_ambiguous=$4,reconciliation_complete=$5,reconciliation_checked_at=$6 WHERE campaign_id=$7 AND subscriber_id=$8 AND state='uncertain' AND provider_ref IS NOT DISTINCT FROM $9 AND provider_message_id IS NOT DISTINCT FROM $10 AND reconciliation_cursor IS NOT DISTINCT FROM $11 AND reconciliation_cursor_history=$12 AND reconciliation_match IS NOT DISTINCT FROM $13 AND reconciliation_ambiguous=$14 AND reconciliation_complete=$15 RETURNING campaign_id")
                .bind(after.cursor).bind(after.cursor_history).bind(after.matched_id).bind(after.ambiguous).bind(after.complete).bind(laravel::now().timestamp().as_second())
                .bind(before.campaign).bind(before.subscriber).bind(before.reference).bind(before.message_id).bind(before.cursor).bind(before.cursor_history).bind(before.matched_id).bind(before.ambiguous).bind(before.complete)
                .select_one().await?.is_some())
        }).await
    }
    async fn apply(&self, event: DeliveryEvent) -> laravel::Result<()> {
        webhook::process(event).await
    }
}
