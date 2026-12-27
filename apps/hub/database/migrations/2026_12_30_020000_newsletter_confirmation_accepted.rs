//! Distinguish provider acceptance from the older generic queue acknowledgement.
//! Existing queued rows are deliberately not relabelled.
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("SET LOCAL lock_timeout='5s'").statement().await?;
    tx.query(
        "ALTER TABLE newsletter_confirmation_messages
         DROP CONSTRAINT newsletter_confirmation_messages_send_state_check,
         ADD CONSTRAINT newsletter_confirmation_messages_send_state_check
             CHECK(send_state IN ('pending','sending','queued','accepted','uncertain','cancelled','failed'))",
    )
    .statement()
    .await?;
    Ok(())
}
