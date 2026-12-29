use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE newsletter_deliveries ADD COLUMN reconciliation_cursor_history TEXT NOT NULL DEFAULT ''")
        .statement()
        .await?;
    Ok(())
}
