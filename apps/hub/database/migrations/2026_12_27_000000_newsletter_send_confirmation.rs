//! Slice P0-4 of `docs/evidence/newsletter-core-sdd.md`, recorded in
//! `docs/architecture/newsletter-send-confirmation.md`: sending an issue records who confirmed it,
//! the revision they reviewed, the audience rule, the recipient count and the sender. No existing
//! row is changed; issues without `confirmed_at` keep reading the live publication sender.
//! Rollback: `database/rollbacks/newsletter_send_confirmation.sql`.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE newsletter_campaigns
            ADD COLUMN confirmed_at BIGINT,
            ADD COLUMN confirmed_by UUID REFERENCES users(id) ON DELETE SET NULL,
            ADD COLUMN confirmed_revision BIGINT,
            ADD COLUMN audience_rule TEXT,
            ADD COLUMN recipient_count INTEGER,
            ADD COLUMN sender_from_name TEXT,
            ADD COLUMN sender_from_email TEXT,
            ADD COLUMN sender_domain_id UUID,
            ADD CONSTRAINT newsletter_campaigns_confirmation_complete CHECK (
                confirmed_at IS NULL OR (
                    confirmed_revision IS NOT NULL AND audience_rule IS NOT NULL
                    AND recipient_count IS NOT NULL AND recipient_count > 0
                )
            ),
            ADD CONSTRAINT newsletter_campaigns_confirmation_sender CHECK (
                (sender_from_email IS NULL) = (sender_from_name IS NULL)
                AND (sender_from_email IS NULL) = (sender_domain_id IS NULL)
            )",
    )
    .statement()
    .await?;
    Ok(())
}
