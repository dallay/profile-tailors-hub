use laravel::db::{self, FromRow};
use serde::Serialize;

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Summary {
    pub total_links: i64,
    pub active_links: i64,
    pub archived_links: i64,
    pub total_clicks: i64,
}

#[derive(FromRow, Serialize)]
pub(crate) struct TopLink {
    pub id: uuid::Uuid,
    pub slug: String,
    pub destination: String,
    pub clicks: i64,
    pub archived: bool,
    pub expires_at: Option<i64>,
}

pub(crate) async fn summarize(workspace: uuid::Uuid, now: i64) -> laravel::Result<(Summary, Vec<TopLink>)> {
    db::transaction(async move |tx| {
        let summary = tx
            .query(
                "SELECT COUNT(*) AS total_links,
                        COUNT(*) FILTER (WHERE NOT archived AND (expires_at IS NULL OR expires_at>$2)) AS active_links,
                        COUNT(*) FILTER (WHERE archived) AS archived_links,
                        COALESCE(SUM(clicks),0) AS total_clicks
                 FROM short_links WHERE workspace_id=$1",
            )
            .bind(workspace)
            .bind(now)
            .select_as::<Summary>()
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| laravel::abort(500))?;
        let top_links = tx
            .query("SELECT id,slug,destination,clicks,archived,expires_at FROM short_links WHERE workspace_id=$1 ORDER BY clicks DESC,id DESC LIMIT 10")
            .bind(workspace)
            .select_as::<TopLink>()
            .await?;
        Ok((summary, top_links))
    })
    .await
}
