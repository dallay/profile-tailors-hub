use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE newsletter_confirmation_messages
         ADD COLUMN confirmation_digest TEXT,
         ADD COLUMN token_encrypted TEXT,
         ADD COLUMN send_state TEXT NOT NULL DEFAULT 'queued' CHECK(send_state IN ('pending','sending','queued','uncertain','cancelled')),
         ADD COLUMN claimed_at BIGINT",
    )
    .statement()
    .await?;
    tx.query("CREATE INDEX newsletter_confirmation_pending ON newsletter_confirmation_messages(provider_ref) WHERE send_state='pending'")
        .statement()
        .await?;
    Ok(())
}
