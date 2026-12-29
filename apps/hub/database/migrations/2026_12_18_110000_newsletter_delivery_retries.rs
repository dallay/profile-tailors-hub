use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE newsletter_deliveries ADD COLUMN attempts INTEGER NOT NULL DEFAULT 0 CHECK(attempts >= 0), ADD COLUMN retry_at BIGINT")
        .statement()
        .await?;
    tx.query("CREATE INDEX newsletter_delivery_due ON newsletter_deliveries(retry_at,campaign_id,subscriber_id) WHERE state='pending'")
        .statement()
        .await?;
    Ok(())
}
