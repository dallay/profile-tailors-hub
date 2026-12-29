use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE newsletter_deliveries DROP CONSTRAINT newsletter_deliveries_state_check")
        .statement()
        .await?;
    tx.query("ALTER TABLE newsletter_deliveries ADD CONSTRAINT newsletter_deliveries_state_check CHECK(state IN ('pending','sending','sent','uncertain','suppressed','failed'))")
        .statement()
        .await?;
    Ok(())
}
