use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Fail cleanly if another transaction prevents the atomic index build from starting.
    tx.query("SET LOCAL lock_timeout = '5s'").statement().await?;

    // Suppression webhooks must find the address across all publications.
    tx.query("CREATE INDEX newsletter_subscribers_email_idx ON newsletter_subscribers(email)")
        .statement()
        .await?;

    // Null referrers cannot match either the count query or the composite foreign key.
    // Avoid indexing status: consent transitions should remain eligible for HOT updates.
    tx.query("CREATE INDEX newsletter_subscribers_referrer_idx ON newsletter_subscribers(publication_id,referred_by) WHERE referred_by IS NOT NULL")
        .statement()
        .await?;
    Ok(())
}
