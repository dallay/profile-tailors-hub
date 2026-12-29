-- Rollback for migration 2026_12_23_000000_social_visibility (step 2 of
-- docs/architecture/social-ownership-and-accounts.md).
--
-- Only before step 3. It refuses when any Social row is shared, when a later migration is
-- recorded, or when this migration isn't recorded as applied. Once step 3 ships, roll forward
-- instead: dropping visibility would turn shared rows private.
--
-- Order: revert the code first (the insert shim keeps the reverted code's inserts working),
-- then run this as one statement, for example `psql -v ON_ERROR_STOP=1 -f social_visibility.sql`.
-- It is atomic and blocks Social reads and writes while it runs. Besides the schema, it
-- deletes exactly one ledger row, this migration's, so redeploying the step later applies it
-- again and backfills from user_id. No other migration history is touched.
DO $rollback$
BEGIN
    LOCK TABLE migrations IN SHARE ROW EXCLUSIVE MODE;
    -- Hold every Social table before the shared-row check, so it sees every committed row and
    -- nothing can be shared before the drops. Requests touch these tables in different orders,
    -- so never wait while holding one: take all four or none, then retry.
    FOR attempt IN 1..100 LOOP
        BEGIN
            LOCK TABLE posts, media_files, social_connections, social_posting_schedules
                IN ACCESS EXCLUSIVE MODE NOWAIT;
            EXIT;
        EXCEPTION WHEN lock_not_available THEN
            IF attempt = 100 THEN
                RAISE EXCEPTION 'social_visibility rollback refused: Social tables stayed busy, try again';
            END IF;
            PERFORM pg_sleep(0.1);
        END;
    END LOOP;
    IF NOT EXISTS (SELECT FROM migrations WHERE migration = '2026_12_23_000000_social_visibility') THEN
        RAISE EXCEPTION 'social_visibility rollback refused: the migration is not recorded as applied';
    END IF;
    IF EXISTS (SELECT FROM migrations WHERE migration > '2026_12_23_000000_social_visibility') THEN
        RAISE EXCEPTION 'social_visibility rollback refused: a later migration is recorded, roll forward instead';
    END IF;
    IF EXISTS (SELECT FROM posts WHERE visibility <> 'private')
        OR EXISTS (SELECT FROM media_files WHERE visibility <> 'private')
        OR EXISTS (SELECT FROM social_connections WHERE visibility <> 'private')
        OR EXISTS (SELECT FROM social_posting_schedules WHERE visibility <> 'private') THEN
        RAISE EXCEPTION 'social_visibility rollback refused: some rows are shared, roll forward instead';
    END IF;

    DROP TRIGGER posts_created_by ON posts;
    DROP TRIGGER media_files_created_by ON media_files;
    DROP TRIGGER social_connections_created_by ON social_connections;
    DROP TRIGGER social_posting_schedules_created_by ON social_posting_schedules;
    DROP FUNCTION social_created_by();
    ALTER TABLE posts DROP CONSTRAINT posts_workspace_fkey,
        DROP COLUMN visibility, DROP COLUMN created_by, DROP COLUMN updated_by;
    ALTER TABLE media_files DROP CONSTRAINT media_files_workspace_fkey,
        DROP COLUMN visibility, DROP COLUMN created_by, DROP COLUMN updated_by;
    ALTER TABLE social_connections DROP CONSTRAINT social_connections_workspace_fkey,
        DROP COLUMN visibility, DROP COLUMN created_by, DROP COLUMN updated_by;
    ALTER TABLE social_posting_schedules DROP CONSTRAINT social_posting_schedules_workspace_fkey,
        DROP COLUMN visibility, DROP COLUMN created_by, DROP COLUMN updated_by;

    DELETE FROM migrations WHERE migration = '2026_12_23_000000_social_visibility';
END
$rollback$;
