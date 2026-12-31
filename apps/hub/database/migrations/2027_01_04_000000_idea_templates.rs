use laravel::db::Transaction;

/// Templates in the content garden: reusable starting points for ideas and posts, private to their
/// author or shared with the workspace, as ideas are. A new table only; nothing existing changes
/// except the member-removal trigger, which now also takes a leaving member's private templates.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in [
        "CREATE TABLE idea_templates (
            id UUID PRIMARY KEY DEFAULT uuidv7() CHECK (NOT uuid_extract_version(id) IS DISTINCT FROM 7),
            workspace_id UUID NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
            created_by UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            updated_by UUID REFERENCES users(id) ON DELETE SET NULL,
            visibility TEXT NOT NULL CHECK (visibility IN ('private','workspace')),
            title TEXT NOT NULL CHECK (char_length(title) BETWEEN 1 AND 120),
            -- An emoji shown beside the name; a few code points cover flags and skin tones.
            icon TEXT CHECK (char_length(icon) BETWEEN 1 AND 16),
            -- A line for later about when to use it.
            description TEXT NOT NULL DEFAULT '' CHECK (char_length(description) <= 200),
            body TEXT NOT NULL DEFAULT '' CHECK (char_length(body) <= 5000),
            revision BIGINT NOT NULL DEFAULT 1,
            created_at BIGINT NOT NULL,
            updated_at BIGINT NOT NULL
        )",
        // The templates page: one workspace's templates, newest change first.
        "CREATE INDEX idea_templates_list ON idea_templates(workspace_id, updated_at DESC)",
        // A member who leaves takes their private ideas and templates with them.
        "CREATE OR REPLACE FUNCTION ideas_member_removed() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
            DELETE FROM ideas WHERE workspace_id=OLD.workspace_id AND created_by=OLD.user_id AND visibility='private';
            DELETE FROM idea_templates WHERE workspace_id=OLD.workspace_id AND created_by=OLD.user_id AND visibility='private';
            RETURN OLD;
         END $$",
    ] {
        tx.query(statement).statement().await?;
    }
    Ok(())
}
