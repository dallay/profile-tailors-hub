use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("CREATE TABLE newsletter_dispatch_monitor (id SMALLINT PRIMARY KEY CHECK(id=1), last_started_at BIGINT, last_succeeded_at BIGINT, last_failed_at BIGINT)").statement().await?;
    Ok(())
}
