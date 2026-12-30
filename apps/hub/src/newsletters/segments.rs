use laravel::db::{self, FromRow, Transaction};
use serde::Serialize;

#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Segment {
    pub id: uuid::Uuid,
    pub name: String,
    pub status: Option<String>,
    pub consent_source: Option<String>,
    pub subscriber_count: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct NewSegment {
    #[validate(required, max_length(120))]
    name: String,
    #[validate(max_length(32))]
    status: Option<String>,
    #[validate(max_length(500))]
    consent_source: Option<String>,
}

pub(crate) async fn list(tx: &mut Transaction<'_>, publication: uuid::Uuid) -> laravel::Result<Vec<Segment>> {
    tx.query(
        "WITH subscriber_counts AS (
             SELECT status, consent_source, COUNT(*) AS cnt
             FROM newsletter_subscribers
             WHERE publication_id=$1
             GROUP BY status, consent_source
         ),
         page_segments AS (
             SELECT id, name, status, consent_source
             FROM newsletter_segments
             WHERE publication_id=$1
             ORDER BY name, id
             LIMIT 100
         )
         SELECT g.id, g.name, g.status, g.consent_source,
                COALESCE(SUM(c.cnt), 0)::bigint AS subscriber_count
         FROM page_segments g
         LEFT JOIN subscriber_counts c
           ON (g.status IS NULL OR c.status=g.status)
          AND (g.consent_source IS NULL OR c.consent_source=g.consent_source)
         GROUP BY g.id, g.name, g.status, g.consent_source
         ORDER BY g.name, g.id",
    )
    .bind(publication)
    .select_as::<Segment>()
    .await
}

pub(crate) async fn find(
    tx: &mut Transaction<'_>,
    publication: uuid::Uuid,
    id: uuid::Uuid,
) -> laravel::Result<Option<Segment>> {
    let mut segments = tx
        .query(
            "SELECT g.id,g.name,g.status,g.consent_source,
         (SELECT COUNT(*) FROM newsletter_subscribers s WHERE s.publication_id=g.publication_id
            AND (g.status IS NULL OR s.status=g.status)
            AND (g.consent_source IS NULL OR s.consent_source=g.consent_source)) AS subscriber_count
         FROM newsletter_segments g WHERE g.publication_id=$1 AND g.id=$2",
        )
        .bind(publication)
        .bind(id)
        .select_as::<Segment>()
        .await?;
    Ok(segments.pop())
}

pub(crate) async fn create(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
    input: NewSegment,
) -> laravel::Result<uuid::Uuid> {
    let name = input.name.trim().to_owned();
    let status = input
        .status
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    let consent_source = input
        .consent_source
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    if name.is_empty()
        || (status.is_none() && consent_source.is_none())
        || status
            .as_deref()
            .is_some_and(|value| !matches!(value, "subscribed" | "pending" | "unsubscribed"))
    {
        return Err(laravel::abort(422));
    }
    db::transaction(async move |tx| {
        super::authorize_owner(tx, workspace, user).await?;
        let publication = super::publications::resolve(tx, workspace, publication_id).await?;
        let now = laravel::now().timestamp().as_second();
        let row = tx
            .query(
                "INSERT INTO newsletter_segments(workspace_id,publication_id,name,status,consent_source,created_at,updated_at)
                 VALUES($1,$2,$3,$4,$5,$6,$6) ON CONFLICT DO NOTHING RETURNING id",
            )
            .bind(workspace)
            .bind(publication.id)
            .bind(name)
            .bind(status)
            .bind(consent_source)
            .bind(now)
            .select_one()
            .await?;
        let Some(row) = row else { return Err(laravel::abort(409)) };
        let id = row.try_get("id")?;
        crate::outbox::enqueue(tx, &super::Changed { workspace_id: workspace, action: "newsletter_segment_created" }).await?;
        Ok(id)
    })
    .await
}

pub(crate) async fn delete(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
    id: uuid::Uuid,
) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        super::authorize_owner(tx, workspace, user).await?;
        let publication = super::publications::resolve(tx, workspace, publication_id).await?;
        tx.query("DELETE FROM newsletter_segments WHERE id=$1 AND workspace_id=$2 AND publication_id=$3 RETURNING id")
            .bind(id)
            .bind(workspace)
            .bind(publication.id)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        crate::outbox::enqueue(
            tx,
            &super::Changed {
                workspace_id: workspace,
                action: "newsletter_segment_deleted",
            },
        )
        .await?;
        Ok(())
    })
    .await
}
