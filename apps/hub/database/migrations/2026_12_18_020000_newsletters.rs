use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE newsletter_subscribers (
        id BIGSERIAL PRIMARY KEY, workspace_id BIGINT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
        email VARCHAR(254) NOT NULL, consent_source VARCHAR(500) NOT NULL, consented_at BIGINT NOT NULL,
        status TEXT NOT NULL DEFAULT 'subscribed' CHECK (status IN ('subscribed','unsubscribed')),
        unsubscribed_at BIGINT, UNIQUE(workspace_id,email)
    )",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE TABLE newsletter_campaigns (
        id BIGSERIAL PRIMARY KEY, workspace_id BIGINT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
        subject VARCHAR(200) NOT NULL, body TEXT NOT NULL, revision BIGINT NOT NULL DEFAULT 1,
        created_at BIGINT NOT NULL, updated_at BIGINT NOT NULL
    )",
    )
    .statement()
    .await?;
    Ok(())
}
