//! Step 5b-2 of `docs/architecture/social-ownership-and-accounts.md`: a member shares their own
//! private account only by asking, and an owner approves or rejects the request. The request row is
//! the record of who consented, who decided and when.
//!
//! Roll forward only.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "CREATE TABLE social_account_share_requests (
            id UUID PRIMARY KEY DEFAULT uuidv7(),
            workspace_id UUID NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
            -- Kept after a disconnect, so the record of a decided request survives its account.
            account_id UUID REFERENCES social_accounts(id) ON DELETE SET NULL,
            requested_by UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            status TEXT NOT NULL DEFAULT 'pending'
                CHECK (status IN ('pending','approved','rejected','withdrawn','cancelled')),
            requested_at BIGINT NOT NULL,
            decided_by UUID REFERENCES users(id) ON DELETE SET NULL,
            decided_at BIGINT
        )",
        // One open request per account keeps a repeated click from asking twice.
        "CREATE UNIQUE INDEX social_account_share_requests_one_pending
            ON social_account_share_requests(account_id) WHERE status = 'pending'",
        // A disconnect, a member's removal or an archived workspace takes the account away; a
        // request waiting for it can no longer be approved.
        "CREATE FUNCTION social_account_share_cancelled() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
            UPDATE social_account_share_requests
               SET status='cancelled', decided_at=EXTRACT(EPOCH FROM now())::bigint
             WHERE account_id=OLD.id AND status='pending';
            RETURN OLD;
         END $$",
        "CREATE TRIGGER social_account_share_cancelled BEFORE DELETE ON social_accounts
            FOR EACH ROW EXECUTE FUNCTION social_account_share_cancelled()",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
