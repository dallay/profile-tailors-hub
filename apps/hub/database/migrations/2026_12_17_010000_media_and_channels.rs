use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "CREATE TABLE media_blobs (
           workspace_id bigint REFERENCES workspaces(id) ON DELETE CASCADE,
           digest text NOT NULL, content bytea NOT NULL, mime text NOT NULL,
           PRIMARY KEY(workspace_id,digest)
        )",
        "CREATE TABLE media_files (
           id bigserial PRIMARY KEY, workspace_id bigint NOT NULL, user_id bigint NOT NULL,
           digest text NOT NULL, name text NOT NULL,
           UNIQUE(workspace_id,user_id,id),
           FOREIGN KEY(workspace_id,user_id) REFERENCES workspace_memberships(workspace_id,user_id) ON DELETE CASCADE,
           FOREIGN KEY(workspace_id,digest) REFERENCES media_blobs(workspace_id,digest) ON DELETE CASCADE
        )",
        "CREATE INDEX media_references ON media_files(workspace_id,digest)",
        "CREATE FUNCTION collect_media_blob() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
           DELETE FROM media_blobs WHERE workspace_id=OLD.workspace_id AND digest=OLD.digest
           AND NOT EXISTS (SELECT FROM media_files WHERE workspace_id=OLD.workspace_id AND digest=OLD.digest);
           RETURN OLD;
         END $$",
        "CREATE TRIGGER collect_media AFTER DELETE ON media_files FOR EACH ROW EXECUTE FUNCTION collect_media_blob()",
        "ALTER TABLE posts ADD COLUMN media_id bigint, ADD COLUMN idea boolean NOT NULL DEFAULT false,
            ADD COLUMN network text NOT NULL DEFAULT 'linkedin' CHECK(network IN ('linkedin','threads')),
            ADD FOREIGN KEY(workspace_id,user_id,media_id) REFERENCES media_files(workspace_id,user_id,id)",
        "CREATE INDEX attached_images ON posts(media_id)",
        "ALTER TABLE social_connections DROP CONSTRAINT social_connections_pkey,
           ADD COLUMN network text NOT NULL DEFAULT 'linkedin',
           ADD PRIMARY KEY(workspace_id,user_id,network)",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
