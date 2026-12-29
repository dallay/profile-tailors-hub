-- Rollback for migration 2026_12_27_000000_newsletter_send_confirmation (slice P0-4,
-- docs/architecture/newsletter-send-confirmation.md).
--
-- Only while no issue has been confirmed. It refuses when any issue records a confirmation, when
-- a later migration is recorded, or when this migration isn't recorded as applied. Once an issue
-- has been confirmed, roll forward instead: dropping the columns would lose who sent it, what
-- they reviewed and which sender it went out from.
--
-- Order: revert the code first, then run this as one statement, for example
-- `psql -v ON_ERROR_STOP=1 -f newsletter_send_confirmation.sql`. It is atomic and blocks issue
-- reads and writes while it runs. Besides the schema it deletes exactly one ledger row, this
-- migration's, so a later deploy applies the migration again.
DO $rollback$
DECLARE
    this_migration CONSTANT TEXT := '2026_12_27_000000_newsletter_send_confirmation';
BEGIN
    LOCK TABLE migrations IN SHARE ROW EXCLUSIVE MODE;
    LOCK TABLE newsletter_campaigns IN ACCESS EXCLUSIVE MODE;
    IF NOT EXISTS (SELECT FROM migrations WHERE migration = this_migration) THEN
        RAISE EXCEPTION 'newsletter_send_confirmation rollback refused: the migration is not recorded as applied';
    END IF;
    IF EXISTS (SELECT FROM migrations WHERE migration > this_migration) THEN
        RAISE EXCEPTION 'newsletter_send_confirmation rollback refused: a later migration is recorded, roll forward instead';
    END IF;
    IF EXISTS (SELECT FROM newsletter_campaigns WHERE confirmed_at IS NOT NULL) THEN
        RAISE EXCEPTION 'newsletter_send_confirmation rollback refused: some issues record a send confirmation, roll forward instead';
    END IF;

    ALTER TABLE newsletter_campaigns
        DROP CONSTRAINT newsletter_campaigns_confirmation_sender,
        DROP CONSTRAINT newsletter_campaigns_confirmation_complete,
        DROP COLUMN sender_domain_id, DROP COLUMN sender_from_email, DROP COLUMN sender_from_name,
        DROP COLUMN recipient_count, DROP COLUMN audience_rule, DROP COLUMN confirmed_revision,
        DROP COLUMN confirmed_by, DROP COLUMN confirmed_at;

    DELETE FROM migrations WHERE migration = this_migration;
END
$rollback$;
