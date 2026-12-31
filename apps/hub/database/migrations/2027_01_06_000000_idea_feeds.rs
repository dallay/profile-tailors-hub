use laravel::db::Transaction;

/// Feeds in the content garden: RSS and Atom sources a workspace follows, and the articles read from
/// them. Feeds are the workspace's, like groups and tags. New tables only; nothing existing changes.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in [
        "SET LOCAL lock_timeout = '5s'",
        "CREATE TABLE idea_feeds (
            id UUID PRIMARY KEY DEFAULT uuidv7() CHECK (NOT uuid_extract_version(id) IS DISTINCT FROM 7),
            workspace_id UUID NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
            created_by UUID REFERENCES users(id) ON DELETE SET NULL,
            -- The feed document itself, after following any page that only links to it.
            url TEXT NOT NULL CHECK (char_length(url) <= 2048),
            title TEXT NOT NULL CHECK (char_length(title) BETWEEN 1 AND 200),
            site_url TEXT CHECK (char_length(site_url) <= 2048),
            -- Validators for a conditional request, so an unchanged feed costs one 304.
            etag TEXT CHECK (char_length(etag) <= 512),
            last_modified TEXT CHECK (char_length(last_modified) <= 512),
            next_fetch_at BIGINT NOT NULL,
            fetched_at BIGINT,
            failures INT NOT NULL DEFAULT 0 CHECK (failures >= 0),
            -- Why the last fetch failed, as a code the page translates.
            error TEXT CHECK (error IN ('blocked','unreachable','status','too_large','not_a_feed')),
            created_at BIGINT NOT NULL,
            UNIQUE (workspace_id, url)
        )",
        // The refresh worker takes the feeds whose turn has come, oldest turn first.
        "CREATE INDEX idea_feeds_due ON idea_feeds(next_fetch_at)",
        "CREATE TABLE idea_feed_items (
            id UUID PRIMARY KEY DEFAULT uuidv7() CHECK (NOT uuid_extract_version(id) IS DISTINCT FROM 7),
            feed_id UUID NOT NULL REFERENCES idea_feeds(id) ON DELETE CASCADE,
            guid TEXT NOT NULL CHECK (char_length(guid) BETWEEN 1 AND 2048),
            title TEXT NOT NULL CHECK (char_length(title) BETWEEN 1 AND 300),
            url TEXT CHECK (char_length(url) <= 2048),
            summary TEXT NOT NULL DEFAULT '' CHECK (char_length(summary) <= 600),
            image_url TEXT CHECK (char_length(image_url) <= 2048),
            author TEXT CHECK (char_length(author) <= 200),
            published_at BIGINT NOT NULL,
            UNIQUE (feed_id, guid)
        )",
        // The page lists a feed's newest articles; retention keeps the newest per feed.
        "CREATE INDEX idea_feed_items_recent ON idea_feed_items(feed_id, published_at DESC, id DESC)",
    ] {
        tx.query(statement).statement().await?;
    }
    Ok(())
}
