use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "CREATE TABLE newsletter_provider_accounts (
            id BIGSERIAL PRIMARY KEY,
            workspace_id BIGINT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
            provider VARCHAR(32) NOT NULL,
            encrypted_key TEXT NOT NULL,
            key_last_four VARCHAR(4) NOT NULL,
            created_at BIGINT NOT NULL,
            updated_at BIGINT NOT NULL,
            UNIQUE(workspace_id,provider),
            UNIQUE(id,workspace_id)
        )",
        "CREATE TABLE newsletter_domains (
            id BIGSERIAL PRIMARY KEY,
            workspace_id BIGINT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
            provider VARCHAR(32) NOT NULL,
            provider_domain_id VARCHAR(128) NOT NULL,
            domain_name VARCHAR(253) NOT NULL,
            region VARCHAR(64) NOT NULL,
            status VARCHAR(32) NOT NULL,
            records JSONB NOT NULL DEFAULT '[]'::jsonb,
            created_at BIGINT NOT NULL,
            updated_at BIGINT NOT NULL,
            UNIQUE(id,workspace_id),
            UNIQUE(workspace_id,provider,domain_name),
            UNIQUE(workspace_id,provider,provider_domain_id)
        )",
        "CREATE TABLE newsletter_publication_senders (
            publication_id BIGINT PRIMARY KEY,
            workspace_id BIGINT NOT NULL,
            from_name VARCHAR(120) NOT NULL,
            from_email VARCHAR(254) NOT NULL,
            domain_id BIGINT NOT NULL,
            updated_at BIGINT NOT NULL,
            FOREIGN KEY(publication_id,workspace_id) REFERENCES newsletter_publications(id,workspace_id) ON DELETE CASCADE,
            FOREIGN KEY(domain_id,workspace_id) REFERENCES newsletter_domains(id,workspace_id) ON DELETE RESTRICT
        )",
        "CREATE INDEX newsletter_domains_workspace_status ON newsletter_domains(workspace_id,status)",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
