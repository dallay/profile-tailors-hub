//! Step 4 of `docs/architecture/social-ownership-and-accounts.md`: an author moves their own
//! private posts, ideas and images to the workspace. A member's move waits for an owner's
//! approval; every moved row is audited, so an owner can undo the rows nobody changed since.
//!
//! Roll forward only, like step 3: the audit is what an undo reads.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "CREATE TABLE social_transfer_requests (
            id UUID PRIMARY KEY DEFAULT uuidv7(),
            workspace_id UUID NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
            author_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            posts BOOLEAN NOT NULL,
            ideas BOOLEAN NOT NULL,
            media BOOLEAN NOT NULL,
            CHECK (posts OR ideas OR media),
            status TEXT NOT NULL DEFAULT 'pending'
                CHECK (status IN ('pending','rejected','cancelled','applied','undone')),
            preview JSONB NOT NULL,
            requested_at BIGINT NOT NULL,
            decided_by UUID REFERENCES users(id) ON DELETE SET NULL,
            decided_at BIGINT,
            undone_by UUID REFERENCES users(id) ON DELETE SET NULL,
            undone_at BIGINT
        )",
        // One open request per author keeps a repeated click from asking twice.
        "CREATE UNIQUE INDEX social_transfer_requests_one_pending
            ON social_transfer_requests(workspace_id, author_id) WHERE status = 'pending'",
        // No foreign key to the moved row: the audit outlives a post deleted after the move.
        "CREATE TABLE social_transfers (
            request_id UUID NOT NULL REFERENCES social_transfer_requests(id) ON DELETE CASCADE,
            entity TEXT NOT NULL CHECK (entity IN ('post','media')),
            entity_id UUID NOT NULL,
            previous_visibility TEXT NOT NULL,
            revision BIGINT,
            moved_by UUID REFERENCES users(id) ON DELETE SET NULL,
            moved_at BIGINT NOT NULL,
            undo_outcome TEXT CHECK (undo_outcome IN ('restored','changed','missing')),
            PRIMARY KEY (request_id, entity, entity_id)
        )",
        // As in step 3, plus: a request the leaving member made is cancelled with them.
        "CREATE OR REPLACE FUNCTION social_member_removed() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
            DELETE FROM posts
             WHERE workspace_id=OLD.workspace_id AND created_by=OLD.user_id AND visibility='private';
            -- The credential leaves with the member, so nothing more is sent on their behalf.
            UPDATE publications SET state='cancelled', error='author_left'
             WHERE state IN ('queued','scheduled')
               AND post_id IN (SELECT id FROM posts WHERE workspace_id=OLD.workspace_id AND user_id=OLD.user_id);
            DELETE FROM media_files
             WHERE workspace_id=OLD.workspace_id AND created_by=OLD.user_id AND visibility='private';
            UPDATE social_transfer_requests SET status='cancelled'
             WHERE workspace_id=OLD.workspace_id AND author_id=OLD.user_id AND status='pending';
            RETURN OLD;
         END $$",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
