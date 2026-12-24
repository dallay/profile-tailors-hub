-- Rollback for migration 2026_12_26_000000_newsletter_structured_content (slice P0-3,
-- docs/architecture/newsletter-structured-content.md).
--
-- Only while every issue is still plain text. It refuses when any issue is stored as a block
-- document, when a later migration is recorded, or when this migration isn't recorded as
-- applied. Once a block issue exists, roll forward instead: reverting only the code keeps sending
-- each issue's plain text, because `body` always holds it.
--
-- Order: revert the code first, then run this as one statement, for example
-- `psql -v ON_ERROR_STOP=1 -f newsletter_structured_content.sql`. It is atomic and blocks issue
-- reads and writes while it runs. Besides the schema it deletes exactly one ledger row, this
-- migration's, so a later deploy applies the migration again. Plain-text bodies are not touched.
DO $rollback$
BEGIN
    LOCK TABLE migrations IN SHARE ROW EXCLUSIVE MODE;
    LOCK TABLE newsletter_campaigns IN ACCESS EXCLUSIVE MODE;
    IF NOT EXISTS (SELECT FROM migrations WHERE migration = '2026_12_26_000000_newsletter_structured_content') THEN
        RAISE EXCEPTION 'newsletter_structured_content rollback refused: the migration is not recorded as applied';
    END IF;
    IF EXISTS (SELECT FROM migrations WHERE migration > '2026_12_26_000000_newsletter_structured_content') THEN
        RAISE EXCEPTION 'newsletter_structured_content rollback refused: a later migration is recorded, roll forward instead';
    END IF;
    IF EXISTS (SELECT FROM newsletter_campaigns WHERE body_format <> 'text') THEN
        RAISE EXCEPTION 'newsletter_structured_content rollback refused: some issues are stored as block documents, roll forward instead';
    END IF;

    DROP TRIGGER newsletter_campaigns_body_guard ON newsletter_campaigns;
    DROP FUNCTION newsletter_campaign_body_guard();
    ALTER TABLE newsletter_campaigns DROP CONSTRAINT newsletter_campaigns_body_document_format,
        DROP COLUMN body_document, DROP COLUMN body_format;

    DELETE FROM migrations WHERE migration = '2026_12_26_000000_newsletter_structured_content';
END
$rollback$;
