use laravel::db::Transaction;

/// Ideas leave Social for their own module, the content garden: a board of groups, tags and
/// ideas, each private to its author or shared with the workspace, as posts are.
///
/// Every existing idea post moves here under the same id, with its images, and its transfer audit
/// rows follow it so an undo still finds it. The source posts are deleted. `posts.idea` stays for
/// this release, because the previous one still reads it during a rollout; a later migration drops
/// it with `posts_tenant_ideas`. An idea the previous release saves after this ran stays a post
/// until that later migration moves the remainder.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // The copy and delete take row locks on posts; fail fast instead of queueing behind traffic.
    tx.query("SET LOCAL lock_timeout = '5s'").statement().await?;
    for statement in [
        // A group without a name is one of the three every workspace starts with; the page names
        // it in the reader's language until someone renames it.
        "CREATE TABLE idea_groups (
            id UUID PRIMARY KEY DEFAULT uuidv7() CHECK (NOT uuid_extract_version(id) IS DISTINCT FROM 7),
            workspace_id UUID NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
            name TEXT CHECK (char_length(name) BETWEEN 1 AND 60),
            preset TEXT CHECK (preset IN ('todo','in_progress','done')),
            position BIGINT NOT NULL,
            created_by UUID REFERENCES users(id) ON DELETE SET NULL,
            created_at BIGINT NOT NULL,
            CHECK (name IS NOT NULL OR preset IS NOT NULL),
            UNIQUE (workspace_id, id)
        )",
        "CREATE INDEX idea_groups_board ON idea_groups(workspace_id, position)",
        "CREATE TABLE ideas (
            id UUID PRIMARY KEY DEFAULT uuidv7() CHECK (NOT uuid_extract_version(id) IS DISTINCT FROM 7),
            workspace_id UUID NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
            created_by UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            updated_by UUID REFERENCES users(id) ON DELETE SET NULL,
            visibility TEXT NOT NULL CHECK (visibility IN ('private','workspace')),
            request_key VARCHAR(64),
            title TEXT NOT NULL DEFAULT '' CHECK (char_length(title) <= 200),
            body TEXT NOT NULL DEFAULT '' CHECK (char_length(body) <= 20000),
            group_id UUID,
            position BIGINT NOT NULL,
            revision BIGINT NOT NULL DEFAULT 1,
            source_url TEXT CHECK (char_length(source_url) <= 2048),
            created_at BIGINT NOT NULL,
            updated_at BIGINT NOT NULL,
            UNIQUE (workspace_id, id),
            UNIQUE (workspace_id, created_by, request_key),
            FOREIGN KEY (workspace_id, group_id) REFERENCES idea_groups(workspace_id, id) ON DELETE SET NULL (group_id)
        )",
        // The board: one workspace's ideas, column by column, in order.
        "CREATE INDEX ideas_board ON ideas(workspace_id, group_id, position)",
        "CREATE INDEX ideas_private ON ideas(workspace_id, created_by) WHERE visibility='private'",
        "CREATE TABLE idea_media (
            idea_id UUID NOT NULL,
            workspace_id UUID NOT NULL,
            media_id UUID NOT NULL,
            position SMALLINT NOT NULL CHECK (position BETWEEN 0 AND 19),
            PRIMARY KEY (idea_id, position),
            UNIQUE (idea_id, media_id),
            FOREIGN KEY (workspace_id, idea_id) REFERENCES ideas(workspace_id, id) ON DELETE CASCADE,
            FOREIGN KEY (workspace_id, media_id) REFERENCES media_files(workspace_id, id) ON DELETE CASCADE
        )",
        "CREATE INDEX idea_media_media ON idea_media(media_id)",
        "CREATE TABLE idea_tags (
            id UUID PRIMARY KEY DEFAULT uuidv7() CHECK (NOT uuid_extract_version(id) IS DISTINCT FROM 7),
            workspace_id UUID NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
            name TEXT NOT NULL CHECK (char_length(name) BETWEEN 1 AND 40),
            color TEXT NOT NULL CHECK (color IN ('gray','red','orange','amber','green','teal','blue','violet','pink')),
            created_by UUID REFERENCES users(id) ON DELETE SET NULL,
            created_at BIGINT NOT NULL,
            UNIQUE (workspace_id, id)
        )",
        "CREATE UNIQUE INDEX idea_tags_name ON idea_tags(workspace_id, lower(name))",
        "CREATE TABLE idea_tag_links (
            idea_id UUID NOT NULL,
            tag_id UUID NOT NULL,
            workspace_id UUID NOT NULL,
            PRIMARY KEY (idea_id, tag_id),
            FOREIGN KEY (workspace_id, idea_id) REFERENCES ideas(workspace_id, id) ON DELETE CASCADE,
            FOREIGN KEY (workspace_id, tag_id) REFERENCES idea_tags(workspace_id, id) ON DELETE CASCADE
        )",
        "CREATE INDEX idea_tag_links_tag ON idea_tag_links(tag_id)",
        // Every workspace starts with the same three columns, however it was created.
        "CREATE FUNCTION idea_default_groups() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
            INSERT INTO idea_groups(workspace_id, preset, position, created_at)
            VALUES (NEW.id, 'todo', 1024, extract(epoch FROM now())::bigint),
                   (NEW.id, 'in_progress', 2048, extract(epoch FROM now())::bigint),
                   (NEW.id, 'done', 3072, extract(epoch FROM now())::bigint);
            RETURN NEW;
         END $$",
        "CREATE TRIGGER workspaces_idea_groups AFTER INSERT ON workspaces
         FOR EACH ROW EXECUTE FUNCTION idea_default_groups()",
        "INSERT INTO idea_groups(workspace_id, preset, position, created_at)
         SELECT w.id, g.preset, g.position, extract(epoch FROM now())::bigint
           FROM workspaces w
          CROSS JOIN (VALUES ('todo', 1024), ('in_progress', 2048), ('done', 3072)) AS g(preset, position)",
        // A member who leaves takes their private ideas with them, as their private posts go.
        "CREATE FUNCTION ideas_member_removed() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
            DELETE FROM ideas WHERE workspace_id=OLD.workspace_id AND created_by=OLD.user_id AND visibility='private';
            RETURN OLD;
         END $$",
        "CREATE TRIGGER ideas_member_removed BEFORE DELETE ON workspace_memberships
         FOR EACH ROW EXECUTE FUNCTION ideas_member_removed()",
        // Transfers move ideas too, and audit them under their own entity.
        "ALTER TABLE social_transfers DROP CONSTRAINT social_transfers_entity_check",
        "ALTER TABLE social_transfers ADD CONSTRAINT social_transfers_entity_check
         CHECK (entity IN ('post','media','idea'))",
        // Legacy ideas, oldest first so the column keeps their order; ids are uuidv7, so id order
        // is creation order.
        "INSERT INTO ideas(id, workspace_id, created_by, updated_by, visibility, request_key, body, position,
                           revision, created_at, updated_at)
         SELECT p.id, p.workspace_id, p.created_by, p.updated_by, p.visibility, p.request_key, p.body,
                1024 * row_number() OVER (PARTITION BY p.workspace_id ORDER BY p.id),
                p.revision,
                extract(epoch FROM uuid_extract_timestamp(p.id))::bigint,
                extract(epoch FROM uuid_extract_timestamp(p.id))::bigint
           FROM posts p WHERE p.idea",
        "INSERT INTO idea_media(idea_id, workspace_id, media_id, position)
         SELECT m.post_id, m.workspace_id, m.media_id, m.position
           FROM post_media m JOIN posts p ON p.id=m.post_id WHERE p.idea",
        "UPDATE social_transfers t SET entity='idea'
           FROM posts p WHERE t.entity='post' AND t.entity_id=p.id AND p.idea",
        "DELETE FROM posts WHERE idea",
    ] {
        tx.query(statement).statement().await?;
    }
    Ok(())
}
