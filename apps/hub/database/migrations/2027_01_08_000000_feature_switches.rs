use laravel::db::Transaction;

/// Features switched on or off for everyone, or for one workspace. No row means the next wider
/// value applies. A new table only; the release before this one ignores it.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in [
        "SET LOCAL lock_timeout = '5s'",
        "CREATE TABLE feature_switches (
            id UUID PRIMARY KEY DEFAULT uuidv7() CHECK (NOT uuid_extract_version(id) IS DISTINCT FROM 7),
            -- The names live in the code, so a new feature needs no migration.
            feature TEXT NOT NULL CHECK (char_length(feature) BETWEEN 1 AND 64),
            -- None for the value everyone gets.
            workspace_id UUID REFERENCES workspaces(id) ON DELETE CASCADE,
            enabled BOOLEAN NOT NULL,
            updated_at BIGINT NOT NULL,
            -- The workspace comes first: a page reads its own rows and everyone's.
            UNIQUE NULLS NOT DISTINCT (workspace_id, feature)
        )",
    ] {
        tx.query(statement).statement().await?;
    }
    Ok(())
}
