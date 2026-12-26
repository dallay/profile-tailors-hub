//! Explicit proof of a claim that has not crossed final provider authorization.
//! Legacy claims are deliberately left unmarked; absence of a correlation proves nothing.
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("SET LOCAL lock_timeout='5s'").statement().await?;
    tx.query("ALTER TABLE newsletter_deliveries ADD COLUMN pre_io_claim_ref TEXT")
        .statement()
        .await?;
    Ok(())
}
