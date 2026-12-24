//! Slice P0-3 of `docs/evidence/newsletter-core-sdd.md`, recorded in
//! `docs/architecture/newsletter-structured-content.md`: an issue body may be a block document.
//! Every existing row stays plain text and its `body` is not touched. A block issue also keeps
//! its rendered plain text in `body`, so every reader of `body` keeps working.
//! Rollback: `database/rollbacks/newsletter_structured_content.sql`.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "ALTER TABLE newsletter_campaigns
            ADD COLUMN body_format TEXT NOT NULL DEFAULT 'text' CHECK (body_format IN ('text','blocks')),
            ADD COLUMN body_document JSONB,
            ADD CONSTRAINT newsletter_campaigns_body_document_format CHECK ((body_format = 'blocks') = (body_document IS NOT NULL))",
        // Code from before this change saves only `body`. On a block issue that would leave a
        // document that no longer matches the text, so such an update is refused.
        "CREATE FUNCTION newsletter_campaign_body_guard() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
            IF OLD.body_format = 'blocks' AND NEW.body IS DISTINCT FROM OLD.body
               AND NEW.body_document IS NOT DISTINCT FROM OLD.body_document THEN
                RAISE EXCEPTION 'newsletter issue % keeps a block document: save it with the block editor', OLD.id;
            END IF;
            RETURN NEW;
         END $$",
        "CREATE TRIGGER newsletter_campaigns_body_guard BEFORE UPDATE OF body ON newsletter_campaigns
            FOR EACH ROW EXECUTE FUNCTION newsletter_campaign_body_guard()",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
