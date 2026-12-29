use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "ALTER TABLE newsletter_subscribers
         ADD COLUMN referral_code TEXT NOT NULL DEFAULT gen_random_uuid()::text,
         ADD COLUMN referred_by BIGINT",
        "CREATE UNIQUE INDEX newsletter_subscribers_publication_referral_code_unique
         ON newsletter_subscribers(publication_id,referral_code)",
        "ALTER TABLE newsletter_subscribers ADD CONSTRAINT newsletter_subscribers_referrer_publication_fk
         FOREIGN KEY(referred_by,publication_id) REFERENCES newsletter_subscribers(id,publication_id)",
        "ALTER TABLE newsletter_subscribers ADD CONSTRAINT newsletter_subscribers_not_self_referred
         CHECK(referred_by IS NULL OR referred_by<>id)",
        "CREATE TABLE newsletter_recommendations (
            id BIGSERIAL PRIMARY KEY,
            workspace_id BIGINT NOT NULL,
            publication_id BIGINT NOT NULL,
            name VARCHAR(120) NOT NULL,
            url TEXT NOT NULL CHECK(url ~ '^https://[^[:space:]]+$'),
            description VARCHAR(500) NOT NULL DEFAULT '',
            enabled BOOLEAN NOT NULL DEFAULT true,
            position SMALLINT NOT NULL DEFAULT 0 CHECK(position BETWEEN 0 AND 100),
            created_at BIGINT NOT NULL,
            updated_at BIGINT NOT NULL,
            FOREIGN KEY(publication_id,workspace_id) REFERENCES newsletter_publications(id,workspace_id) ON DELETE CASCADE
        )",
        "CREATE UNIQUE INDEX newsletter_recommendations_publication_url_unique
         ON newsletter_recommendations(publication_id,url)",
        "CREATE INDEX newsletter_recommendations_publication_order
         ON newsletter_recommendations(publication_id,enabled,id)",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
