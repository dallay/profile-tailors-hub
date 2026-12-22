use laravel::db::Transaction;

// PostgreSQL 18+. Run with writers stopped. The temporary map is shared by
// every reference, including historical records whose parent has been deleted.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "DO $$ BEGIN
            IF EXISTS (SELECT FROM newsletter_sequence_runs WHERE status IN ('queued','running','waiting'))
               OR EXISTS (SELECT FROM jobs) THEN
                RAISE EXCEPTION 'Drain queued jobs and active newsletter sequences before migrating identifiers';
            END IF;
        END $$",
        "CREATE TEMP TABLE business_keys (
            entity text, legacy bigint, replacement uuid DEFAULT uuidv7() NOT NULL,
            PRIMARY KEY(entity, legacy)
        ) ON COMMIT DROP",
        "CREATE FUNCTION pg_temp.business_key(kind text, previous bigint) RETURNS uuid
         LANGUAGE plpgsql STRICT AS $$
         DECLARE result uuid;
         BEGIN
            SELECT replacement INTO STRICT result FROM business_keys WHERE entity=kind AND legacy=previous;
            RETURN result;
         END $$",
        include_str!("../business_keys.sql"),
        "DROP FUNCTION pg_temp.business_key(text,bigint)",
        "ALTER TABLE workspace_activity DROP CONSTRAINT workspace_activity_pkey,
            ADD UNIQUE(event_id), ADD COLUMN id UUID DEFAULT uuidv7() PRIMARY KEY
            CHECK (uuid_extract_version(id) IS NOT DISTINCT FROM 7)",
        "ALTER TABLE newsletter_subscribers ADD UNIQUE(id,workspace_id)",
        // Only authenticated grants issued before this upgrade need the old pair.
        "CREATE TABLE newsletter_legacy_unsubscribe (
            legacy_workspace BIGINT NOT NULL,
            legacy_subscriber BIGINT NOT NULL,
            subscriber_id UUID NOT NULL UNIQUE,
            workspace_id UUID NOT NULL,
            FOREIGN KEY(subscriber_id,workspace_id) REFERENCES newsletter_subscribers(id,workspace_id) ON DELETE CASCADE,
            PRIMARY KEY(legacy_workspace,legacy_subscriber)
        )",
        "INSERT INTO newsletter_legacy_unsubscribe(legacy_workspace,legacy_subscriber,subscriber_id,workspace_id)
            SELECT w.legacy,s.legacy,n.id,n.workspace_id FROM newsletter_subscribers n
            JOIN business_keys s ON s.entity='newsletter_subscribers' AND s.replacement=n.id
            JOIN business_keys w ON w.entity='workspaces' AND w.replacement=n.workspace_id",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
