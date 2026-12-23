//! Step 2 of `docs/architecture/social-ownership-and-accounts.md`: every Social row gets a
//! visibility and its author. Existing rows become `private` and are attributed to the author
//! they already had, so no reader sees anything new. Rollback: `database/rollbacks/social_visibility.sql`.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        // Code from before this step inserts rows without `created_by`; fill it from the author so
        // reverting the code alone stays safe.
        "CREATE FUNCTION social_created_by() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
            NEW.created_by := COALESCE(NEW.created_by, NEW.user_id);
            RETURN NEW;
         END $$",
    )
    .statement()
    .await?;
    for sql in [
        "ALTER TABLE posts
            ADD COLUMN visibility TEXT NOT NULL DEFAULT 'private' CHECK (visibility IN ('private','workspace')),
            ADD COLUMN created_by UUID REFERENCES users(id) ON DELETE CASCADE,
            ADD COLUMN updated_by UUID REFERENCES users(id) ON DELETE SET NULL,
            ADD CONSTRAINT posts_workspace_fkey FOREIGN KEY (workspace_id) REFERENCES workspaces(id) ON DELETE CASCADE",
        "UPDATE posts SET created_by=user_id, updated_by=user_id",
        "ALTER TABLE posts ALTER COLUMN created_by SET NOT NULL",
        "CREATE TRIGGER posts_created_by BEFORE INSERT ON posts FOR EACH ROW EXECUTE FUNCTION social_created_by()",
        "ALTER TABLE media_files
            ADD COLUMN visibility TEXT NOT NULL DEFAULT 'private' CHECK (visibility IN ('private','workspace')),
            ADD COLUMN created_by UUID REFERENCES users(id) ON DELETE CASCADE,
            ADD COLUMN updated_by UUID REFERENCES users(id) ON DELETE SET NULL,
            ADD CONSTRAINT media_files_workspace_fkey FOREIGN KEY (workspace_id) REFERENCES workspaces(id) ON DELETE CASCADE",
        "UPDATE media_files SET created_by=user_id, updated_by=user_id",
        "ALTER TABLE media_files ALTER COLUMN created_by SET NOT NULL",
        "CREATE TRIGGER media_files_created_by BEFORE INSERT ON media_files FOR EACH ROW EXECUTE FUNCTION social_created_by()",
        "ALTER TABLE social_connections
            ADD COLUMN visibility TEXT NOT NULL DEFAULT 'private' CHECK (visibility IN ('private','workspace')),
            ADD COLUMN created_by UUID REFERENCES users(id) ON DELETE CASCADE,
            ADD COLUMN updated_by UUID REFERENCES users(id) ON DELETE SET NULL,
            ADD CONSTRAINT social_connections_workspace_fkey FOREIGN KEY (workspace_id) REFERENCES workspaces(id) ON DELETE CASCADE",
        "UPDATE social_connections SET created_by=user_id, updated_by=user_id",
        "ALTER TABLE social_connections ALTER COLUMN created_by SET NOT NULL",
        "CREATE TRIGGER social_connections_created_by BEFORE INSERT ON social_connections
            FOR EACH ROW EXECUTE FUNCTION social_created_by()",
        "ALTER TABLE social_posting_schedules
            ADD COLUMN visibility TEXT NOT NULL DEFAULT 'private' CHECK (visibility IN ('private','workspace')),
            ADD COLUMN created_by UUID REFERENCES users(id) ON DELETE CASCADE,
            ADD COLUMN updated_by UUID REFERENCES users(id) ON DELETE SET NULL,
            ADD CONSTRAINT social_posting_schedules_workspace_fkey
                FOREIGN KEY (workspace_id) REFERENCES workspaces(id) ON DELETE CASCADE",
        "UPDATE social_posting_schedules SET created_by=user_id, updated_by=user_id",
        "ALTER TABLE social_posting_schedules ALTER COLUMN created_by SET NOT NULL",
        "CREATE TRIGGER social_posting_schedules_created_by BEFORE INSERT ON social_posting_schedules
            FOR EACH ROW EXECUTE FUNCTION social_created_by()",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
