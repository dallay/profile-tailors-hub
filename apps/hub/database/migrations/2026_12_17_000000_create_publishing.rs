use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "CREATE TABLE social_connections (
            workspace_id BIGINT NOT NULL, user_id BIGINT NOT NULL,
            driver TEXT NOT NULL, subject TEXT NOT NULL, credential TEXT NOT NULL, expires_at BIGINT NOT NULL,
            PRIMARY KEY(workspace_id,user_id),
            FOREIGN KEY(workspace_id,user_id) REFERENCES workspace_memberships(workspace_id,user_id) ON DELETE CASCADE
        )",
        "CREATE TABLE posts (
            id BIGSERIAL PRIMARY KEY, workspace_id BIGINT NOT NULL, user_id BIGINT NOT NULL,
            request_key VARCHAR(64) NOT NULL, UNIQUE(workspace_id,user_id,request_key),
            body TEXT NOT NULL, revision BIGINT NOT NULL DEFAULT 1,
            FOREIGN KEY(workspace_id,user_id) REFERENCES workspace_memberships(workspace_id,user_id) ON DELETE CASCADE
        )",
        "CREATE INDEX posts_author ON posts(workspace_id,user_id,id)",
        "CREATE TABLE publications (
            post_id BIGINT PRIMARY KEY REFERENCES posts(id) ON DELETE CASCADE,
            state TEXT NOT NULL CHECK(state IN ('draft','scheduled','queued','publishing','published','failed','uncertain','cancelled')),
            due_at BIGINT, zone TEXT, driver TEXT, subject TEXT, external_id TEXT, error TEXT,
            attempts INTEGER NOT NULL DEFAULT 0, claimed_at BIGINT
        )",
        "CREATE INDEX publications_due ON publications(state,due_at)",
        "CREATE TABLE publication_attempts (
            post_id BIGINT REFERENCES publications(post_id) ON DELETE CASCADE,
            number INTEGER NOT NULL, started_at BIGINT NOT NULL, outcome TEXT NOT NULL,
            PRIMARY KEY(post_id,number)
        )",
        // An archived workspace must never send a backlog on restoration.
        "CREATE FUNCTION stop_scheduled_posts() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
            UPDATE publications SET state='cancelled' WHERE state IN ('queued','scheduled')
              AND post_id IN (SELECT id FROM posts WHERE workspace_id=NEW.id);
            DELETE FROM social_connections WHERE workspace_id=NEW.id;
            RETURN NEW;
         END $$",
        "CREATE TRIGGER stop_scheduled_posts AFTER UPDATE OF archived_at ON workspaces
         FOR EACH ROW WHEN (NEW.archived_at IS NOT NULL) EXECUTE FUNCTION stop_scheduled_posts()",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
