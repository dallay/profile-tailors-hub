use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE newsletter_campaigns ADD COLUMN state TEXT NOT NULL DEFAULT 'draft' CHECK(state IN ('draft','queued'))").statement().await?;
    tx.query(
        "CREATE TABLE newsletter_deliveries (
        campaign_id BIGINT NOT NULL REFERENCES newsletter_campaigns(id) ON DELETE CASCADE,
        subscriber_id BIGINT NOT NULL REFERENCES newsletter_subscribers(id) ON DELETE CASCADE,
        state TEXT NOT NULL DEFAULT 'pending' CHECK(state IN ('pending','sending','sent','uncertain','suppressed')),
        claimed_at BIGINT, PRIMARY KEY(campaign_id,subscriber_id)
    )",
    )
    .statement()
    .await?;
    tx.query("CREATE INDEX newsletter_delivery_pending ON newsletter_deliveries(state,campaign_id,subscriber_id)")
        .statement()
        .await?;
    Ok(())
}
