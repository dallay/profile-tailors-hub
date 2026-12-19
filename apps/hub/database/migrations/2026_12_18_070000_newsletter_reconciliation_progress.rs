use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE newsletter_deliveries ADD COLUMN reconciliation_cursor TEXT, ADD COLUMN reconciliation_match TEXT, ADD COLUMN reconciliation_ambiguous BOOLEAN NOT NULL DEFAULT FALSE, ADD COLUMN reconciliation_complete BOOLEAN NOT NULL DEFAULT FALSE, ADD COLUMN reconciliation_checked_at BIGINT")
        .statement().await?;
    Ok(())
}
