//! A publication's language (`docs/architecture/newsletter-publication-language.md`), declared by
//! its email HTML instead of `und`. Existing publications get no language: nobody chose one for
//! them, so their HTML keeps declaring `und` until an owner does.
//! Rollback: `database/rollbacks/newsletter_publication_language.sql`.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE newsletter_publications
            ADD COLUMN language TEXT,
            ADD CONSTRAINT newsletter_publications_language CHECK (language IS NULL OR language IN ('en','es'))",
    )
    .statement()
    .await?;
    Ok(())
}
