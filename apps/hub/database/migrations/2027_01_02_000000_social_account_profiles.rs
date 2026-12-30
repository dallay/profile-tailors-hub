use laravel::db::Transaction;

/// When each channel account's name and picture were last read from its provider. The profile
/// refresh asks again only for accounts read more than a week ago, a few at a time, so the column
/// starts empty and every account is read once, in batches, after this ships.
///
/// Adding a nullable column and an index on a table with one row per connected profile is quick,
/// and the previous release ignores both, so a rollback of the code needs no schema change.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("SET LOCAL lock_timeout = '5s'").statement().await?;
    for statement in [
        "ALTER TABLE social_accounts ADD COLUMN profile_checked_at BIGINT",
        // The refresh's own scan: connected accounts with a provider, oldest check first.
        "CREATE INDEX social_accounts_profile_due ON social_accounts (profile_checked_at NULLS FIRST, id)
          WHERE health = 'connected' AND driver <> 'simulated'",
    ] {
        tx.query(statement).statement().await?;
    }
    Ok(())
}
