use laravel::db::Transaction;

pub use links_core::infrastructure::PostgresLinkStore;

pub(crate) struct Overview {
    pub link_count: i64,
    pub clicks: i64,
}

pub(crate) async fn overview(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    user: uuid::Uuid,
) -> laravel::Result<Overview> {
    crate::workspaces::access::role(tx, workspace, user, crate::workspaces::access::Lock::Exclusive).await?;

    let row = tx
        .query(
            "SELECT COUNT(*) AS link_count, COALESCE(SUM(clicks),0)::bigint AS clicks
             FROM short_links WHERE workspace_id=$1",
        )
        .bind(workspace)
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(500))?;
    Ok(Overview {
        link_count: row.try_get("link_count")?,
        clicks: row.try_get("clicks")?,
    })
}
