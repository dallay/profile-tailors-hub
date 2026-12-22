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
    tx.query(
        "SELECT w.id FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id
         WHERE w.id=$1 AND m.user_id=$2 AND w.archived_at IS NULL FOR UPDATE OF w,m",
    )
    .bind(workspace)
    .bind(user)
    .select_one()
    .await?
    .ok_or_else(|| laravel::abort(404))?;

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
