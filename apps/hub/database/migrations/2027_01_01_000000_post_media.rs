use laravel::db::Transaction;

/// Lets a post carry several images, in order, and records where an imported image came from.
///
/// `posts.media_id` stays and the application keeps writing the first image to it, so a rollback
/// to the previous release still publishes the cover image. A later migration drops it.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("SET LOCAL lock_timeout = '5s'").statement().await?;
    for statement in [
        // Target of the attachment's tenant key, so an attachment never crosses workspaces.
        "ALTER TABLE posts ADD CONSTRAINT posts_workspace_id_id_key UNIQUE (workspace_id, id)",
        "CREATE TABLE post_media (
            post_id UUID NOT NULL,
            workspace_id UUID NOT NULL,
            media_id UUID NOT NULL,
            position SMALLINT NOT NULL CHECK (position BETWEEN 0 AND 19),
            PRIMARY KEY (post_id, position),
            UNIQUE (post_id, media_id),
            FOREIGN KEY (workspace_id, post_id) REFERENCES posts(workspace_id, id) ON DELETE CASCADE,
            FOREIGN KEY (workspace_id, media_id) REFERENCES media_files(workspace_id, id) ON DELETE CASCADE
        )",
        // Which posts use an image: the library's "in use" mark and the delete guard.
        "CREATE INDEX post_media_media ON post_media(media_id)",
        "INSERT INTO post_media(post_id, workspace_id, media_id, position)
         SELECT id, workspace_id, media_id, 0 FROM posts WHERE media_id IS NOT NULL",
        // Credit for an image imported from a stock provider such as Unsplash.
        "ALTER TABLE media_files
            ADD COLUMN provider TEXT,
            ADD COLUMN provider_id TEXT,
            ADD COLUMN credit_name TEXT,
            ADD COLUMN credit_url TEXT,
            ADD CONSTRAINT media_files_provider_pair CHECK ((provider IS NULL) = (provider_id IS NULL))",
    ] {
        tx.query(statement).statement().await?;
    }
    Ok(())
}
