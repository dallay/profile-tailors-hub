use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE newsletter_delivery_correlations
         ADD COLUMN provider_message_id TEXT,
         ADD COLUMN provider_outcome TEXT NOT NULL DEFAULT ''",
    )
    .statement()
    .await?;
    tx.query("UPDATE newsletter_delivery_correlations c SET provider_message_id=d.provider_message_id,provider_outcome=COALESCE(d.provider_outcome,'') FROM newsletter_deliveries d WHERE d.provider_ref=c.provider_ref")
        .statement()
        .await?;
    Ok(())
}
