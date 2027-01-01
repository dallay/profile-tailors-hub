use laravel::db::Transaction;

/// Stores ordered multi-post Threads items and their per-item images and publication checkpoints.
///
/// Item 0 stays synchronized with `posts.body`, `posts.media_id`, and `post_media` so list views,
/// calendar views, and single-post code paths continue to work without regressions.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("SET LOCAL lock_timeout = '5s'").statement().await?;
    for statement in [
        "CREATE TABLE post_thread_items (
            post_id UUID NOT NULL,
            workspace_id UUID NOT NULL,
            position SMALLINT NOT NULL CHECK (position BETWEEN 0 AND 19),
            body TEXT NOT NULL,
            state TEXT NOT NULL DEFAULT 'pending' CHECK (state IN ('pending','published','mocked','failed','uncertain')),
            external_id TEXT,
            error TEXT,
            published_at BIGINT,
            PRIMARY KEY (post_id, position),
            UNIQUE (workspace_id, post_id, position),
            FOREIGN KEY (workspace_id, post_id) REFERENCES posts(workspace_id, id) ON DELETE CASCADE
        )",
        "CREATE TABLE post_thread_item_media (
            post_id UUID NOT NULL,
            item_position SMALLINT NOT NULL CHECK (item_position BETWEEN 0 AND 19),
            workspace_id UUID NOT NULL,
            media_id UUID NOT NULL,
            position SMALLINT NOT NULL CHECK (position BETWEEN 0 AND 19),
            PRIMARY KEY (post_id, item_position, position),
            UNIQUE (post_id, item_position, media_id),
            FOREIGN KEY (workspace_id, post_id, item_position)
                REFERENCES post_thread_items(workspace_id, post_id, position) ON DELETE CASCADE,
            FOREIGN KEY (workspace_id, media_id) REFERENCES media_files(workspace_id, id) ON DELETE CASCADE
        )",
        "CREATE INDEX post_thread_item_media_media ON post_thread_item_media(media_id)",
    ] {
        tx.query(statement).statement().await?;
    }
    Ok(())
}
