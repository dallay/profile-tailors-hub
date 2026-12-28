use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE newsletter_global_suppressions (
            email VARCHAR(254) PRIMARY KEY CHECK(email = lower(email)),
            reason TEXT NOT NULL CHECK(reason IN ('bounced','complained')),
            created_at BIGINT NOT NULL
        )",
    )
    .statement()
    .await?;
    Ok(())
}
