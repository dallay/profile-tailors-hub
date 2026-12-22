use laravel::db::{FromRow, Transaction};
use serde::Serialize;

#[derive(FromRow, Serialize)]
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

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Deliverability {
    pub bounced: i64,
    pub complained: i64,
}

pub(crate) async fn summarize(
    tx: &mut Transaction<'_>,
    publication: uuid::Uuid,
) -> laravel::Result<(Analytics, Deliverability)> {
    let analytics = tx
        .query(
            "SELECT
                (SELECT COUNT(*) FROM newsletter_subscribers WHERE publication_id=$1) AS subscribers,
                (SELECT COUNT(*) FROM newsletter_subscribers WHERE publication_id=$1 AND status='subscribed') AS active_subscribers,
                (SELECT COUNT(*) FROM newsletter_deliveries d JOIN newsletter_campaigns c ON c.id=d.campaign_id WHERE c.publication_id=$1 AND d.state='sent') AS sent,
                (SELECT COUNT(*) FROM newsletter_deliveries d JOIN newsletter_campaigns c ON c.id=d.campaign_id WHERE c.publication_id=$1 AND d.state IN ('pending','sending')) AS pending,
                (SELECT COUNT(*) FROM newsletter_deliveries d JOIN newsletter_campaigns c ON c.id=d.campaign_id WHERE c.publication_id=$1 AND d.state='uncertain') AS uncertain,
                (SELECT COUNT(*) FROM newsletter_deliveries d JOIN newsletter_campaigns c ON c.id=d.campaign_id WHERE c.publication_id=$1 AND d.state='failed') AS failed,
                (SELECT COUNT(*) FROM newsletter_deliveries d JOIN newsletter_campaigns c ON c.id=d.campaign_id WHERE c.publication_id=$1 AND d.state='suppressed') AS suppressed",
        )
        .bind(publication)
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(500))?;
    let deliverability = tx
        .query(
            "SELECT
                COUNT(*) FILTER (WHERE d.provider_outcome LIKE 'bounced%') AS bounced,
                COUNT(*) FILTER (WHERE d.provider_outcome='complained') AS complained
             FROM newsletter_deliveries d JOIN newsletter_campaigns c ON c.id=d.campaign_id
             WHERE c.publication_id=$1",
        )
        .bind(publication)
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(500))?;
    Ok((
        Analytics {
            subscribers: analytics.try_get("subscribers")?,
            active_subscribers: analytics.try_get("active_subscribers")?,
            sent: analytics.try_get("sent")?,
            pending: analytics.try_get("pending")?,
            uncertain: analytics.try_get("uncertain")?,
            failed: analytics.try_get("failed")?,
            suppressed: analytics.try_get("suppressed")?,
        },
        Deliverability {
            bounced: deliverability.try_get("bounced")?,
            complained: deliverability.try_get("complained")?,
        },
    ))
}
