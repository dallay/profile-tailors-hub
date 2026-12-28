use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE short_links (
        id BIGSERIAL PRIMARY KEY,
        workspace_id BIGINT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
        slug VARCHAR(64) NOT NULL UNIQUE,
        destination TEXT NOT NULL,
        archived BOOLEAN NOT NULL DEFAULT FALSE,
        expires_at BIGINT,
        clicks BIGINT NOT NULL DEFAULT 0,
        revision BIGINT NOT NULL DEFAULT 1,
        created_at BIGINT NOT NULL
    )",
    )
    .statement()
    .await?;
    tx.query("CREATE INDEX short_links_workspace ON short_links(workspace_id,id DESC)")
        .statement()
        .await?;
    Ok(())
}
