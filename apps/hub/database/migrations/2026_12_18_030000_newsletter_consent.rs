use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE newsletter_subscribers DROP CONSTRAINT newsletter_subscribers_status_check")
        .statement()
        .await?;
    tx.query("ALTER TABLE newsletter_subscribers ADD CONSTRAINT newsletter_subscribers_status_check CHECK (status IN ('pending','subscribed','unsubscribed'))").statement().await?;
    tx.query("ALTER TABLE newsletter_subscribers ADD COLUMN confirmation_digest TEXT, ADD COLUMN confirmation_expires BIGINT").statement().await?;
    tx.query("CREATE UNIQUE INDEX newsletter_confirmation_digest ON newsletter_subscribers(confirmation_digest) WHERE confirmation_digest IS NOT NULL").statement().await?;
    Ok(())
}
