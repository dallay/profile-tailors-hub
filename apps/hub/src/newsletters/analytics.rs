use laravel::db::{FromRow, Transaction};
use serde::Serialize;

#[derive(Default, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Analytics {
    pub subscribers: i64,
    pub active_subscribers: i64,
    pub sent: i64,
    pub pending: i64,
    pub uncertain: i64,
    pub failed: i64,
    pub suppressed: i64,
}

#[derive(Default, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Deliverability {
    pub bounced: i64,
    pub complained: i64,
}

pub(crate) async fn summarize(
    tx: &mut Transaction<'_>,
    publication: uuid::Uuid,
) -> laravel::Result<(Analytics, Deliverability)> {
    // One pass over each table; every count is a FILTER over the same publication-scoped rows.
    let row = tx
        .query(
            "SELECT s.*, d.* FROM
                (SELECT COUNT(*) AS subscribers,
                        COUNT(*) FILTER (WHERE status='subscribed') AS active_subscribers
                 FROM newsletter_subscribers WHERE publication_id=$1) s
             CROSS JOIN
                (SELECT COUNT(*) FILTER (WHERE d.state='sent') AS sent,
                        COUNT(*) FILTER (WHERE d.state IN ('pending','sending')) AS pending,
                        COUNT(*) FILTER (WHERE d.state='uncertain') AS uncertain,
                        COUNT(*) FILTER (WHERE d.state='failed') AS failed,
                        COUNT(*) FILTER (WHERE d.state='suppressed') AS suppressed,
                        COUNT(*) FILTER (WHERE d.provider_outcome LIKE 'bounced%') AS bounced,
                        COUNT(*) FILTER (WHERE d.provider_outcome='complained') AS complained
                 FROM newsletter_deliveries d JOIN newsletter_campaigns c ON c.id=d.campaign_id
                 WHERE c.publication_id=$1) d",
        )
        .bind(publication)
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(500))?;
    Ok((
        Analytics {
            subscribers: row.try_get("subscribers")?,
            active_subscribers: row.try_get("active_subscribers")?,
            sent: row.try_get("sent")?,
            pending: row.try_get("pending")?,
            uncertain: row.try_get("uncertain")?,
            failed: row.try_get("failed")?,
            suppressed: row.try_get("suppressed")?,
        },
        Deliverability {
            bounced: row.try_get("bounced")?,
            complained: row.try_get("complained")?,
        },
    ))
}
