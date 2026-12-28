use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("CREATE INDEX newsletter_campaigns_workspace_id_id_desc ON newsletter_campaigns(workspace_id,id DESC)")
        .statement()
        .await?;
    Ok(())
}
