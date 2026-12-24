//! Step 5a of `docs/architecture/social-ownership-and-accounts.md`: a channel account becomes an
//! entity. Every legacy connection becomes a private account owned by its author, and publications
//! record the account they were queued through. Nobody can see or do anything new yet.
//!
//! Roll forward only. For one release `social_connections` mirrors the private accounts in both
//! directions, so code from before this step keeps reading and writing a consistent table, and a
//! disconnect made by either version never leaves a usable credential in the other table.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "CREATE TABLE social_accounts (
            id UUID PRIMARY KEY DEFAULT uuidv7(),
            workspace_id UUID NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
            provider TEXT NOT NULL CHECK (provider IN ('linkedin','threads')),
            provider_account_id TEXT NOT NULL,
            driver TEXT NOT NULL,
            delivery_target TEXT NOT NULL CHECK (delivery_target IN ('live','wiremock','simulated')),
            display_name TEXT,
            avatar_url TEXT,
            scopes TEXT,
            health TEXT NOT NULL DEFAULT 'connected' CHECK (health IN ('connected','needs_reconnect')),
            credential TEXT NOT NULL,
            expires_at BIGINT NOT NULL,
            visibility TEXT NOT NULL DEFAULT 'private' CHECK (visibility IN ('private','workspace')),
            members_can_publish BOOLEAN NOT NULL DEFAULT false,
            connected_by UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            connected_at BIGINT,
            updated_by UUID REFERENCES users(id) ON DELETE SET NULL,
            updated_at BIGINT,
            -- The credential is the connector's identity, so it leaves with them.
            FOREIGN KEY (workspace_id, connected_by)
                REFERENCES workspace_memberships(workspace_id, user_id) ON DELETE CASCADE
        )",
        "CREATE UNIQUE INDEX social_accounts_shared_identity
            ON social_accounts(workspace_id, provider, provider_account_id) WHERE visibility = 'workspace'",
        // Two members may each hold a private connection to the same provider identity, as before.
        "CREATE UNIQUE INDEX social_accounts_private_key
            ON social_accounts(workspace_id, connected_by, provider) WHERE visibility = 'private'",
        "INSERT INTO social_accounts
            (workspace_id, provider, provider_account_id, driver, delivery_target, credential, expires_at,
             connected_by, updated_by)
         SELECT workspace_id, network, subject, driver, delivery_target, credential, expires_at,
                user_id, updated_by
           FROM social_connections",
        "ALTER TABLE publications
            ADD COLUMN account_id UUID REFERENCES social_accounts(id) ON DELETE SET NULL",
        "UPDATE publications d SET account_id = a.id
           FROM posts p, social_accounts a
          WHERE p.id = d.post_id AND a.workspace_id = p.workspace_id AND a.connected_by = p.user_id
            AND a.visibility = 'private' AND a.provider = p.network
            AND a.driver = d.driver AND a.provider_account_id = d.subject",
        // Each mirror writes only what differs, so a write bounces once and stops.
        "CREATE FUNCTION social_accounts_mirror() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
            IF TG_OP <> 'INSERT' AND OLD.visibility = 'private' AND (TG_OP = 'DELETE'
               OR (NEW.visibility, NEW.workspace_id, NEW.connected_by, NEW.provider)
                  IS DISTINCT FROM ('private', OLD.workspace_id, OLD.connected_by, OLD.provider)) THEN
                DELETE FROM social_connections
                 WHERE workspace_id = OLD.workspace_id AND user_id = OLD.connected_by AND network = OLD.provider;
            END IF;
            IF TG_OP <> 'DELETE' AND NEW.visibility = 'private' THEN
                INSERT INTO social_connections AS c
                    (workspace_id, user_id, network, driver, subject, credential, expires_at, delivery_target,
                     created_by, updated_by)
                VALUES (NEW.workspace_id, NEW.connected_by, NEW.provider, NEW.driver, NEW.provider_account_id,
                        NEW.credential, NEW.expires_at, NEW.delivery_target, NEW.connected_by,
                        COALESCE(NEW.updated_by, NEW.connected_by))
                ON CONFLICT (workspace_id, user_id, network) DO UPDATE SET
                    driver = excluded.driver, subject = excluded.subject, credential = excluded.credential,
                    expires_at = excluded.expires_at, delivery_target = excluded.delivery_target,
                    updated_by = excluded.updated_by
                WHERE (c.driver, c.subject, c.credential, c.expires_at, c.delivery_target)
                      IS DISTINCT FROM (excluded.driver, excluded.subject, excluded.credential,
                                        excluded.expires_at, excluded.delivery_target);
            END IF;
            RETURN NULL;
         END $$",
        "CREATE TRIGGER social_accounts_mirror AFTER INSERT OR UPDATE OR DELETE ON social_accounts
            FOR EACH ROW EXECUTE FUNCTION social_accounts_mirror()",
        "CREATE FUNCTION social_connections_mirror() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
            IF TG_OP <> 'INSERT' AND (TG_OP = 'DELETE'
               OR (NEW.workspace_id, NEW.user_id, NEW.network)
                  IS DISTINCT FROM (OLD.workspace_id, OLD.user_id, OLD.network)) THEN
                DELETE FROM social_accounts
                 WHERE workspace_id = OLD.workspace_id AND connected_by = OLD.user_id
                   AND provider = OLD.network AND visibility = 'private';
            END IF;
            IF TG_OP <> 'DELETE' THEN
                INSERT INTO social_accounts AS a
                    (workspace_id, connected_by, provider, provider_account_id, driver, delivery_target,
                     credential, expires_at, connected_at, updated_by, updated_at)
                VALUES (NEW.workspace_id, NEW.user_id, NEW.network, NEW.subject, NEW.driver, NEW.delivery_target,
                        NEW.credential, NEW.expires_at, extract(epoch FROM now())::bigint, NEW.updated_by,
                        extract(epoch FROM now())::bigint)
                ON CONFLICT (workspace_id, connected_by, provider) WHERE visibility = 'private' DO UPDATE SET
                    provider_account_id = excluded.provider_account_id, driver = excluded.driver,
                    delivery_target = excluded.delivery_target, credential = excluded.credential,
                    expires_at = excluded.expires_at, updated_by = excluded.updated_by,
                    updated_at = excluded.updated_at,
                    -- A new credential is a reconnect; an old version of the code clears the flag too.
                    health = CASE WHEN a.credential IS DISTINCT FROM excluded.credential
                                  THEN 'connected' ELSE a.health END
                WHERE (a.provider_account_id, a.driver, a.delivery_target, a.credential, a.expires_at)
                      IS DISTINCT FROM (excluded.provider_account_id, excluded.driver, excluded.delivery_target,
                                        excluded.credential, excluded.expires_at);
            END IF;
            RETURN NULL;
         END $$",
        "CREATE TRIGGER social_connections_mirror AFTER INSERT OR UPDATE OR DELETE ON social_connections
            FOR EACH ROW EXECUTE FUNCTION social_connections_mirror()",
        // An archived workspace must never send a backlog on restoration.
        "CREATE OR REPLACE FUNCTION stop_scheduled_posts() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
            UPDATE publications SET state='cancelled' WHERE state IN ('queued','scheduled')
              AND post_id IN (SELECT id FROM posts WHERE workspace_id=NEW.id);
            DELETE FROM social_accounts WHERE workspace_id=NEW.id;
            DELETE FROM social_connections WHERE workspace_id=NEW.id;
            RETURN NEW;
         END $$",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
