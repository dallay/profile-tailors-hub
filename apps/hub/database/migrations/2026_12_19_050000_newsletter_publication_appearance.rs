use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE newsletter_publications
         ADD COLUMN description TEXT NOT NULL DEFAULT '',
         ADD COLUMN accent_color VARCHAR(7) NOT NULL DEFAULT '#d946ef',
         ADD COLUMN public_enabled BOOLEAN NOT NULL DEFAULT true",
    )
    .statement()
    .await?;
    Ok(())
}
