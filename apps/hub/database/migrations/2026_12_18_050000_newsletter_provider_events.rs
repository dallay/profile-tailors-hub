use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "ALTER TABLE newsletter_deliveries ADD COLUMN provider_ref TEXT, ADD COLUMN provider_message_id TEXT, ADD COLUMN provider_outcome TEXT",
        "CREATE UNIQUE INDEX newsletter_delivery_provider_ref ON newsletter_deliveries(provider_ref) WHERE provider_ref IS NOT NULL",
        "CREATE UNIQUE INDEX newsletter_delivery_provider_message ON newsletter_deliveries(provider_message_id) WHERE provider_message_id IS NOT NULL",
        "CREATE TABLE newsletter_provider_suppressions (workspace_id BIGINT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE, subscriber_id BIGINT NOT NULL REFERENCES newsletter_subscribers(id) ON DELETE CASCADE, reason TEXT NOT NULL CHECK(reason IN ('bounced','complained')), created_at BIGINT NOT NULL, PRIMARY KEY(workspace_id,subscriber_id))",
        "CREATE TABLE newsletter_provider_events (event_id VARCHAR(128) PRIMARY KEY, event_type VARCHAR(32) NOT NULL, received_at BIGINT NOT NULL)",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
