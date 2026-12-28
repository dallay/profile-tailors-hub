use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE newsletter_publications (
            id BIGSERIAL PRIMARY KEY,
            workspace_id BIGINT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
            name VARCHAR(120) NOT NULL,
            created_at BIGINT NOT NULL,
            updated_at BIGINT NOT NULL,
            UNIQUE(id,workspace_id)
        )",
    )
    .statement()
    .await?;
    tx.query("CREATE UNIQUE INDEX newsletter_publications_workspace_name_unique ON newsletter_publications(workspace_id,lower(name))")
        .statement()
        .await?;
    let now = laravel::now().timestamp().as_second();
    tx.query(
        "INSERT INTO newsletter_publications(workspace_id,name,created_at,updated_at)
         SELECT id,'Main publication',$1,$1 FROM workspaces",
    )
    .bind(now)
    .statement()
    .await?;

    tx.query("ALTER TABLE newsletter_campaigns ADD COLUMN publication_id BIGINT")
        .statement()
        .await?;
    tx.query("ALTER TABLE newsletter_subscribers ADD COLUMN publication_id BIGINT")
        .statement()
        .await?;
    tx.query(
        "UPDATE newsletter_campaigns c SET publication_id=p.id
         FROM newsletter_publications p WHERE p.workspace_id=c.workspace_id",
    )
    .statement()
    .await?;
    tx.query(
        "UPDATE newsletter_subscribers s SET publication_id=p.id
         FROM newsletter_publications p WHERE p.workspace_id=s.workspace_id",
    )
    .statement()
    .await?;

    for sql in [
        "ALTER TABLE newsletter_campaigns ALTER COLUMN publication_id SET NOT NULL",
        "ALTER TABLE newsletter_subscribers ALTER COLUMN publication_id SET NOT NULL",
        "ALTER TABLE newsletter_campaigns ADD CONSTRAINT newsletter_campaigns_publication_workspace_fk
         FOREIGN KEY(publication_id,workspace_id) REFERENCES newsletter_publications(id,workspace_id) ON DELETE CASCADE",
        "ALTER TABLE newsletter_subscribers ADD CONSTRAINT newsletter_subscribers_publication_workspace_fk
         FOREIGN KEY(publication_id,workspace_id) REFERENCES newsletter_publications(id,workspace_id) ON DELETE CASCADE",
        "ALTER TABLE newsletter_subscribers DROP CONSTRAINT newsletter_subscribers_workspace_id_email_key",
        "CREATE UNIQUE INDEX newsletter_subscribers_publication_email_unique ON newsletter_subscribers(publication_id,email)",
        "CREATE INDEX newsletter_campaigns_publication_id_id_desc ON newsletter_campaigns(publication_id,id DESC)",
        "CREATE INDEX newsletter_subscribers_publication_id_id_desc ON newsletter_subscribers(publication_id,id DESC)",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
