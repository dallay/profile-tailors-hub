-- Rollback for migration 2026_12_28_000000_newsletter_publication_language
-- (docs/architecture/newsletter-publication-language.md).
--
-- Only while no publication has a language. It refuses when any publication has one, when a later
-- migration is recorded, or when this migration isn't recorded as applied. Once an owner has
-- chosen a language, roll forward instead: dropping the column would lose that choice.
--
-- Order: revert the code first, then run this as one statement, for example
-- `psql -v ON_ERROR_STOP=1 -f newsletter_publication_language.sql`. It is atomic and blocks
-- publication reads and writes while it runs. Besides the schema it deletes exactly one ledger
-- row, this migration's, so a later deploy applies the migration again.
DO $rollback$
DECLARE
    this_migration CONSTANT TEXT := '2026_12_28_000000_newsletter_publication_language';
BEGIN
    LOCK TABLE migrations IN SHARE ROW EXCLUSIVE MODE;
    LOCK TABLE newsletter_publications IN ACCESS EXCLUSIVE MODE;
    IF NOT EXISTS (SELECT FROM migrations WHERE migration = this_migration) THEN
        RAISE EXCEPTION 'newsletter_publication_language rollback refused: the migration is not recorded as applied';
    END IF;
    IF EXISTS (SELECT FROM migrations WHERE migration > this_migration) THEN
        RAISE EXCEPTION 'newsletter_publication_language rollback refused: a later migration is recorded, roll forward instead';
    END IF;
    IF EXISTS (SELECT FROM newsletter_publications WHERE language IS NOT NULL) THEN
        RAISE EXCEPTION 'newsletter_publication_language rollback refused: some publications have a language, roll forward instead';
    END IF;

    ALTER TABLE newsletter_publications
        DROP CONSTRAINT newsletter_publications_language,
        DROP COLUMN language;

    DELETE FROM migrations WHERE migration = this_migration;
END
$rollback$;
