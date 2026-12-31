use laravel::db::Transaction;

/// Scope pending link domain claims per workspace so an unverified claim in one workspace cannot
/// block or probe another workspace, while keeping verified domains globally unique.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in [
        "ALTER TABLE link_domains DROP CONSTRAINT IF EXISTS link_domains_domain_name_key",
        "ALTER TABLE link_domains DROP CONSTRAINT IF EXISTS link_domains_verification_host_key",
        "ALTER TABLE link_domains ADD CONSTRAINT link_domains_workspace_domain_name_key UNIQUE (workspace_id, domain_name)",
        "CREATE UNIQUE INDEX link_domains_verified_domain_name_unique ON link_domains (domain_name) WHERE status = 'verified'",
    ] {
        tx.query(statement).statement().await?;
    }
    Ok(())
}
