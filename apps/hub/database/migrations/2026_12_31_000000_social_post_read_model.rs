use laravel::db::Transaction;

/// Gives each delivery its post's tenant and network, so the Social page reads a bounded window
/// of one workspace's posts through an index instead of every tenant's rows in a state.
///
/// Both columns are immutable copies guarded by a composite foreign key to the post. A trigger
/// fills them on insert, so the previous release keeps writing publications during a rollback.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Fail cleanly instead of queueing behind long transactions; the statements below take
    // ACCESS EXCLUSIVE / SHARE locks on posts and publications for the length of the migration.
    tx.query("SET LOCAL lock_timeout = '5s'").statement().await?;
    for statement in [
        // Target of the composite key; also the keyset index for the "All posts" and "Ideas" lists.
        "ALTER TABLE posts ADD CONSTRAINT posts_workspace_network_id UNIQUE (workspace_id, network, id)",
        "ALTER TABLE publications ADD COLUMN workspace_id UUID, ADD COLUMN network TEXT",
        "UPDATE publications d SET workspace_id=p.workspace_id, network=p.network FROM posts p WHERE p.id=d.post_id",
        "CREATE FUNCTION social_publication_tenant() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
             SELECT workspace_id, network INTO NEW.workspace_id, NEW.network FROM posts WHERE id = NEW.post_id;
             RETURN NEW;
         END $$",
        "CREATE TRIGGER publications_tenant BEFORE INSERT ON publications
         FOR EACH ROW EXECUTE FUNCTION social_publication_tenant()",
        "ALTER TABLE publications ALTER COLUMN workspace_id SET NOT NULL, ALTER COLUMN network SET NOT NULL",
        "ALTER TABLE publications ADD CONSTRAINT publications_post_tenant
         FOREIGN KEY (workspace_id, network, post_id) REFERENCES posts(workspace_id, network, id) ON DELETE CASCADE",
        // Pending deliveries always carry their time, so the queue's (due_at, id) cursor is total.
        "ALTER TABLE publications ADD CONSTRAINT publications_pending_due
         CHECK (state NOT IN ('scheduled','queued','publishing') OR due_at IS NOT NULL)",
        // A delivery may name only an account of its own workspace and network. Disconnecting the
        // account still clears just the reference.
        "ALTER TABLE social_accounts ADD CONSTRAINT social_accounts_tenant_id UNIQUE (workspace_id, provider, id)",
        "ALTER TABLE publications ADD CONSTRAINT publications_account_tenant
         FOREIGN KEY (workspace_id, network, account_id) REFERENCES social_accounts(workspace_id, provider, id)
         ON DELETE SET NULL (account_id)",
        // The Ideas list: without it the planner walks the primary key across every tenant's newer
        // posts to find a tenant's few ideas.
        "CREATE INDEX posts_tenant_ideas ON posts(workspace_id, network, id) WHERE idea",
        // Tab counts and the per-state lists (drafts, sent, needs attention), newest first.
        "CREATE INDEX publications_tenant_state ON publications(workspace_id, network, state, post_id)",
        // The queue, earliest first, and the slots it holds.
        "CREATE INDEX publications_tenant_pending ON publications(workspace_id, network, due_at, post_id)
         WHERE state IN ('queued','scheduled','publishing')",
        // Calendar windows.
        "CREATE INDEX publications_tenant_dated ON publications(workspace_id, network, due_at, post_id)
         WHERE due_at IS NOT NULL AND state <> 'cancelled'",
    ] {
        tx.query(statement).statement().await?;
    }
    Ok(())
}
