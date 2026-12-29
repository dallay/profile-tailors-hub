use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE link_domains (
            id BIGSERIAL PRIMARY KEY,
            workspace_id BIGINT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
            domain_name VARCHAR(253) NOT NULL UNIQUE,
            verification_host VARCHAR(300) NOT NULL UNIQUE,
            verification_token CHAR(32) NOT NULL,
            status TEXT NOT NULL DEFAULT 'pending' CHECK(status IN ('pending','verified')),
            created_at BIGINT NOT NULL,
            updated_at BIGINT NOT NULL,
            verified_at BIGINT,
            UNIQUE(id,workspace_id)
        )",
    )
    .statement()
    .await?;
    tx.query("CREATE INDEX link_domains_workspace_status ON link_domains(workspace_id,status)")
        .statement()
        .await?;
    Ok(())
}
