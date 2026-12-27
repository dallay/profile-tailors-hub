//! A new consent cycle invalidates earlier automatic unsubscribe grants. Existing rows and
//! versionless/legacy grants start at generation zero. An already-pending re-consent with a
//! retained unsubscribe timestamp demonstrably began a later cycle, so it starts at one.
//! Roll forward only once versioned links have been issued.
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE newsletter_subscribers ADD COLUMN consent_generation BIGINT NOT NULL DEFAULT 0,
         ADD CONSTRAINT newsletter_subscribers_consent_generation CHECK (consent_generation >= 0)",
    )
    .statement()
    .await?;
    // Public signup preserves the old unsubscribe timestamp until double opt-in confirms. No
    // delivery is permitted while pending, so these rows cannot have issued a current-cycle link.
    tx.query(
        "UPDATE newsletter_subscribers SET consent_generation=1 WHERE status='pending' AND unsubscribed_at IS NOT NULL",
    )
    .statement()
    .await?;
    Ok(())
}
