//! Step 3 of `docs/architecture/social-ownership-and-accounts.md`: posts and images may now be
//! shared with the workspace, so a shared row must outlive its author's membership. Leaving a
//! workspace still deletes the member's private rows and stops what would be sent with their
//! credential. Connections and posting schedules stay private and keep their membership cascade.
//!
//! Roll forward only: undoing this would turn shared rows into private rows of their creator.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "ALTER TABLE posts DROP CONSTRAINT posts_workspace_id_user_id_media_id_fkey",
        "ALTER TABLE media_files ADD CONSTRAINT media_files_workspace_id_id_key UNIQUE (workspace_id, id)",
        // An image may belong to another member once both are shared; it stays in the workspace.
        "ALTER TABLE posts ADD CONSTRAINT posts_media_fkey
            FOREIGN KEY (workspace_id, media_id) REFERENCES media_files(workspace_id, id)",
        "ALTER TABLE posts DROP CONSTRAINT posts_workspace_id_user_id_fkey",
        "ALTER TABLE media_files DROP CONSTRAINT media_files_workspace_id_user_id_fkey",
        // Runs inside the removal's own transaction, after the workspace and membership locks the
        // removal already holds, in the same order the delivery worker takes them.
        "CREATE FUNCTION social_member_removed() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
            DELETE FROM posts
             WHERE workspace_id=OLD.workspace_id AND created_by=OLD.user_id AND visibility='private';
            -- The credential leaves with the member, so nothing more is sent on their behalf.
            UPDATE publications SET state='cancelled', error='author_left'
             WHERE state IN ('queued','scheduled')
               AND post_id IN (SELECT id FROM posts WHERE workspace_id=OLD.workspace_id AND user_id=OLD.user_id);
            UPDATE posts SET media_id=NULL
             WHERE workspace_id=OLD.workspace_id AND media_id IN (
                SELECT id FROM media_files
                 WHERE workspace_id=OLD.workspace_id AND created_by=OLD.user_id AND visibility='private');
            DELETE FROM media_files
             WHERE workspace_id=OLD.workspace_id AND created_by=OLD.user_id AND visibility='private';
            RETURN OLD;
         END $$",
        "CREATE TRIGGER social_member_removed BEFORE DELETE ON workspace_memberships
            FOR EACH ROW EXECUTE FUNCTION social_member_removed()",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
