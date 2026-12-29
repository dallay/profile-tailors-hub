use laravel::db::{FromRow, Transaction};

#[derive(FromRow)]
struct DeliveryReference {
    provider_ref: String,
    email: String,
}

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("CREATE TABLE newsletter_delivery_correlations (provider_ref TEXT PRIMARY KEY, recipient_encrypted TEXT NOT NULL)")
        .statement()
        .await?;
    let references: Vec<DeliveryReference> = tx
        .query("SELECT d.provider_ref,s.email FROM newsletter_deliveries d JOIN newsletter_subscribers s ON s.id=d.subscriber_id WHERE d.provider_ref IS NOT NULL AND d.state NOT IN ('pending','suppressed') ORDER BY d.provider_ref")
        .select_as()
        .await?;
    for reference in references {
        tx.query("INSERT INTO newsletter_delivery_correlations(provider_ref,recipient_encrypted) VALUES($1,$2)")
            .bind(reference.provider_ref)
            .bind(laravel::crypt::encrypt(reference.email)?)
            .statement()
            .await?;
    }
    Ok(())
}
