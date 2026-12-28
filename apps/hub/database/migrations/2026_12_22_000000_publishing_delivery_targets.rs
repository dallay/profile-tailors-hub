use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "ALTER TABLE social_connections
         ADD COLUMN delivery_target TEXT NOT NULL DEFAULT 'live'
         CHECK (delivery_target IN ('live','wiremock','simulated'))",
        "UPDATE social_connections SET delivery_target='simulated' WHERE driver='simulated'",
        "ALTER TABLE publications
         ADD COLUMN delivery_target TEXT NOT NULL DEFAULT 'live'
         CHECK (delivery_target IN ('live','wiremock','simulated'))",
        "UPDATE publications SET delivery_target='simulated' WHERE driver='simulated'",
        "ALTER TABLE publications DROP CONSTRAINT publications_state_check",
        "ALTER TABLE publications ADD CONSTRAINT publications_state_check
         CHECK(state IN ('draft','scheduled','queued','publishing','published','mocked','failed','uncertain','cancelled'))",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
