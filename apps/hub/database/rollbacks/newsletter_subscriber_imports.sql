-- Rollback for migration 2026_12_31_010000_newsletter_subscriber_imports (slice P1-8,
-- docs/evidence/newsletter-core-sdd.md decision D9).
--
-- Only while no CSV import has been committed. It refuses when any committed import row exists,
-- when a later migration is recorded, or when this migration is not recorded as applied. Once an
-- import has been committed, roll forward instead: dropping the table would lose consent
-- attestation records and per-batch audit counts.
--
-- Order: revert the code first, then run this as one statement, for example
-- `psql -v ON_ERROR_STOP=1 -f newsletter_subscriber_imports.sql`. It is atomic and deletes
-- exactly one ledger row, this migration's, so a later deploy applies the migration again.
DO $rollback$
DECLARE
    this_migration CONSTANT TEXT := '2026_12_31_010000_newsletter_subscriber_imports';
BEGIN
    LOCK TABLE migrations IN SHARE ROW EXCLUSIVE MODE;
    LOCK TABLE newsletter_subscriber_imports IN ACCESS EXCLUSIVE MODE;
    IF NOT EXISTS (SELECT FROM migrations WHERE migration = this_migration) THEN
        RAISE EXCEPTION 'newsletter_subscriber_imports rollback refused: the migration is not recorded as applied';
    END IF;
    IF EXISTS (SELECT FROM migrations WHERE migration > this_migration) THEN
        RAISE EXCEPTION 'newsletter_subscriber_imports rollback refused: a later migration is recorded, roll forward instead';
    END IF;
    IF EXISTS (SELECT FROM newsletter_subscriber_imports WHERE status <> 'previewed') THEN
        RAISE EXCEPTION 'newsletter_subscriber_imports rollback refused: some subscriber imports have been committed, roll forward instead';
    END IF;

    DROP TABLE newsletter_subscriber_imports;

    DELETE FROM migrations WHERE migration = this_migration;
END
$rollback$;
