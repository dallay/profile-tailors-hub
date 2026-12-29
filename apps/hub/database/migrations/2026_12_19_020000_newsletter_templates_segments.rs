use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "CREATE TABLE newsletter_templates (
            id BIGSERIAL PRIMARY KEY,
            workspace_id BIGINT NOT NULL,
            publication_id BIGINT NOT NULL,
            name VARCHAR(120) NOT NULL,
            subject VARCHAR(200) NOT NULL,
            body TEXT NOT NULL,
            created_at BIGINT NOT NULL,
            updated_at BIGINT NOT NULL,
            UNIQUE(id,publication_id),
            FOREIGN KEY(publication_id,workspace_id) REFERENCES newsletter_publications(id,workspace_id) ON DELETE CASCADE
        )",
        "CREATE UNIQUE INDEX newsletter_templates_publication_name_unique ON newsletter_templates(publication_id,lower(name))",
        "CREATE INDEX newsletter_templates_publication_id_id_desc ON newsletter_templates(publication_id,id DESC)",
        "CREATE TABLE newsletter_segments (
            id BIGSERIAL PRIMARY KEY,
            workspace_id BIGINT NOT NULL,
            publication_id BIGINT NOT NULL,
            name VARCHAR(120) NOT NULL,
            status TEXT CHECK(status IS NULL OR status IN ('subscribed','pending','unsubscribed')),
            consent_source VARCHAR(500),
            created_at BIGINT NOT NULL,
            updated_at BIGINT NOT NULL,
            UNIQUE(id,publication_id),
            CHECK(status IS NOT NULL OR consent_source IS NOT NULL),
            FOREIGN KEY(publication_id,workspace_id) REFERENCES newsletter_publications(id,workspace_id) ON DELETE CASCADE
        )",
        "CREATE UNIQUE INDEX newsletter_segments_publication_name_unique ON newsletter_segments(publication_id,lower(name))",
        "CREATE INDEX newsletter_segments_publication_id_id_desc ON newsletter_segments(publication_id,id DESC)",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
