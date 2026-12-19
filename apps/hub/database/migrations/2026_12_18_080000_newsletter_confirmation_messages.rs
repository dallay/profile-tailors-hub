use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE newsletter_confirmation_messages (
        provider_ref TEXT PRIMARY KEY,
        subscriber_id BIGINT NOT NULL REFERENCES newsletter_subscribers(id) ON DELETE CASCADE
    )",
    )
    .statement()
    .await?;
    Ok(())
}
