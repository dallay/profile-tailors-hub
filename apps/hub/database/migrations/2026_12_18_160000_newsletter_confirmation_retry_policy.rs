use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE newsletter_confirmation_messages
         ADD COLUMN attempts INTEGER NOT NULL DEFAULT 0 CHECK(attempts >= 0),
         ADD COLUMN retry_at BIGINT",
    )
    .statement()
    .await?;
    tx.query(
        "ALTER TABLE newsletter_confirmation_messages
         DROP CONSTRAINT IF EXISTS newsletter_confirmation_messages_send_state_check,
         ADD CONSTRAINT newsletter_confirmation_messages_send_state_check
             CHECK(send_state IN ('pending','sending','queued','uncertain','cancelled','failed'))",
    )
    .statement()
    .await?;
    Ok(())
}
