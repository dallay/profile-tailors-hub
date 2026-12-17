use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE workspace_activity (
            event_id BIGINT PRIMARY KEY,
            workspace_id BIGINT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
            action TEXT NOT NULL,
            occurred_at BIGINT NOT NULL
        )",
    )
    .statement()
    .await?;
    tx.query("CREATE INDEX workspace_activity_workspace_event ON workspace_activity(workspace_id, event_id)")
        .statement()
        .await?;
    Ok(())
}
