//! Step 5b of `docs/architecture/social-ownership-and-accounts.md`: a post goes out through an
//! account, and whoever scheduled it must still be allowed to publish through that account when it
//! is sent. A shared account keeps its own posting schedule; a private account keeps the legacy one,
//! whose key is exactly the private-account key, so code from step 5a still reads it.
//!
//! Roll forward only.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "ALTER TABLE publications ADD COLUMN scheduled_by UUID REFERENCES users(id) ON DELETE SET NULL",
        // Until now only the author could send a post.
        "UPDATE publications d SET scheduled_by = p.user_id FROM posts p
          WHERE p.id = d.post_id AND d.state <> 'draft'",
        "CREATE INDEX publications_account_due ON publications(account_id, state, due_at)",
        "CREATE TABLE social_account_schedules (
            account_id UUID PRIMARY KEY REFERENCES social_accounts(id) ON DELETE CASCADE,
            enabled BOOLEAN NOT NULL DEFAULT false,
            time_zone TEXT NOT NULL DEFAULT 'UTC',
            created_by UUID REFERENCES users(id) ON DELETE SET NULL,
            updated_by UUID REFERENCES users(id) ON DELETE SET NULL
        )",
        "CREATE TABLE social_account_schedule_slots (
            account_id UUID NOT NULL REFERENCES social_account_schedules(account_id) ON DELETE CASCADE,
            weekday SMALLINT NOT NULL CHECK (weekday BETWEEN 1 AND 7),
            local_time TEXT NOT NULL CHECK (local_time ~ '^(?:[01][0-9]|2[0-3]):[0-5][0-9]$'),
            PRIMARY KEY (account_id, weekday, local_time)
        )",
        // Runs inside the removal's own transaction, after the workspace and membership locks the
        // removal already holds, in the same order the delivery worker takes them.
        "CREATE OR REPLACE FUNCTION social_member_removed() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
            DELETE FROM posts
             WHERE workspace_id=OLD.workspace_id AND created_by=OLD.user_id AND visibility='private';
            -- Nothing more is sent on the member's behalf: not what they wrote, not what they
            -- scheduled, and nothing through the accounts that leave with them.
            UPDATE publications SET state='cancelled', error='author_left'
             WHERE state IN ('queued','scheduled')
               AND post_id IN (SELECT id FROM posts WHERE workspace_id=OLD.workspace_id)
               AND (scheduled_by=OLD.user_id
                    OR post_id IN (SELECT id FROM posts WHERE workspace_id=OLD.workspace_id AND user_id=OLD.user_id)
                    OR account_id IN (SELECT id FROM social_accounts
                                       WHERE workspace_id=OLD.workspace_id AND connected_by=OLD.user_id));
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
