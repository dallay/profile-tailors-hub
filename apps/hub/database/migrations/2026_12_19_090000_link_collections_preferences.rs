use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "CREATE TABLE link_collections (
            id BIGSERIAL PRIMARY KEY,
            workspace_id BIGINT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
            name VARCHAR(120) NOT NULL,
            created_at BIGINT NOT NULL,
            updated_at BIGINT NOT NULL,
            UNIQUE(id,workspace_id)
        )",
        "CREATE UNIQUE INDEX link_collections_workspace_name_unique ON link_collections(workspace_id,lower(name))",
        "ALTER TABLE short_links ADD COLUMN collection_id BIGINT",
        "ALTER TABLE short_links ADD CONSTRAINT short_links_collection_workspace_fk
         FOREIGN KEY(collection_id,workspace_id) REFERENCES link_collections(id,workspace_id)",
        "CREATE TABLE link_workspace_preferences (
            workspace_id BIGINT PRIMARY KEY REFERENCES workspaces(id) ON DELETE CASCADE,
            default_domain_id BIGINT,
            updated_at BIGINT NOT NULL,
            FOREIGN KEY(default_domain_id,workspace_id) REFERENCES link_domains(id,workspace_id)
        )",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
