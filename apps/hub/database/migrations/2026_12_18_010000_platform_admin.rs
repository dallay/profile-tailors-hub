use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for query in [
        "CREATE TABLE platform_administrators (user_id BIGINT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE)",
        "CREATE TABLE waitlist_entries (id BIGSERIAL PRIMARY KEY, email TEXT NOT NULL UNIQUE, locale VARCHAR(2) NOT NULL, marketing_consent BOOLEAN NOT NULL, consented_at BIGINT NOT NULL, consent_version TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'waiting' CHECK(status IN ('waiting','invited')))",
        "CREATE TABLE platform_audit (id BIGSERIAL PRIMARY KEY, actor_id BIGINT REFERENCES users(id) ON DELETE SET NULL, action TEXT NOT NULL, subject_id BIGINT, occurred_at BIGINT NOT NULL)",
    ] {
        tx.query(query).statement().await?;
    }
    Ok(())
}
