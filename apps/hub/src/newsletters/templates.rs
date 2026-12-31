use laravel::db::{self, FromRow, Transaction};
use serde::Serialize;

#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Template {
    pub id: uuid::Uuid,
    pub name: String,
    pub subject: String,
    pub body: String,
    pub updated_at: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct NewTemplate {
    #[validate(required, max_length(120))]
    name: String,
    #[validate(required, max_length(200))]
    subject: String,
    #[validate(required, max_length(100_000))]
    body: String,
}

const PREVIEW_CHARS: i32 = 500;

/// Truncated body previews for the templates listing screen; full bodies load on demand via `find`.
pub(crate) async fn list_previews(tx: &mut Transaction<'_>, publication: uuid::Uuid) -> laravel::Result<Vec<Template>> {
    tx.query(
        "SELECT id,name,subject,LEFT(body,$2) AS body,updated_at FROM newsletter_templates
         WHERE publication_id=$1 ORDER BY name,id LIMIT 100",
    )
    .bind(publication)
    .bind(PREVIEW_CHARS)
    .select_as::<Template>()
    .await
}

/// Lightweight template id and name list for sequence step pickers without fetching bodies.
pub(crate) async fn list_names(tx: &mut Transaction<'_>, publication: uuid::Uuid) -> laravel::Result<Vec<Template>> {
    tx.query(
        "SELECT id,name,'' AS subject,'' AS body,updated_at FROM newsletter_templates
         WHERE publication_id=$1 ORDER BY name,id LIMIT 100",
    )
    .bind(publication)
    .select_as::<Template>()
    .await
}

/// Minimal existence probe for the overview setup step (`templates.length > 0`).
pub(crate) async fn exists_stub(tx: &mut Transaction<'_>, publication: uuid::Uuid) -> laravel::Result<Vec<Template>> {
    let row = tx
        .query("SELECT id FROM newsletter_templates WHERE publication_id=$1 ORDER BY id LIMIT 1")
        .bind(publication)
        .select_one()
        .await?;
    Ok(match row {
        Some(row) => vec![Template {
            id: row.try_get("id")?,
            name: String::new(),
            subject: String::new(),
            body: String::new(),
            updated_at: 0,
        }],
        None => Vec::new(),
    })
}

/// Loads one template with its full body for on-demand "Use template" actions.
pub(crate) async fn find(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
    id: uuid::Uuid,
) -> laravel::Result<Template> {
    db::transaction(async move |tx| {
        super::authorize(tx, workspace, user).await?;
        let publication = super::publications::resolve(tx, workspace, publication_id).await?;
        tx.query(
            "SELECT id,name,subject,body,updated_at FROM newsletter_templates
             WHERE id=$1 AND workspace_id=$2 AND publication_id=$3",
        )
        .bind(id)
        .bind(workspace)
        .bind(publication.id)
        .select_one_as::<Template>()
        .await?
        .ok_or_else(|| laravel::abort(404))
    })
    .await
}

pub(crate) async fn create(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
    input: NewTemplate,
) -> laravel::Result<uuid::Uuid> {
    let name = input.name.trim().to_owned();
    let subject = input.subject.trim().to_owned();
    let body = input.body.trim().to_owned();
    if name.is_empty() || subject.is_empty() || body.is_empty() || body.len() > 100_000 {
        return Err(laravel::abort(422));
    }
    db::transaction(async move |tx| {
        super::authorize(tx, workspace, user).await?;
        let publication = super::publications::resolve(tx, workspace, publication_id).await?;
        let now = laravel::now().timestamp().as_second();
        let row = tx
            .query(
                "INSERT INTO newsletter_templates(workspace_id,publication_id,name,subject,body,created_at,updated_at)
                 VALUES($1,$2,$3,$4,$5,$6,$6) ON CONFLICT DO NOTHING RETURNING id",
            )
            .bind(workspace)
            .bind(publication.id)
            .bind(name)
            .bind(subject)
            .bind(body)
            .bind(now)
            .select_one()
            .await?;
        let Some(row) = row else {
            return Err(laravel::abort(409));
        };
        let id = row.try_get("id")?;
        crate::outbox::enqueue(
            tx,
            &super::Changed {
                workspace_id: workspace,
                action: "newsletter_template_created",
            },
        )
        .await?;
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
        tx.query("DELETE FROM newsletter_templates WHERE id=$1 AND workspace_id=$2 AND publication_id=$3 RETURNING id")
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
                action: "newsletter_template_deleted",
            },
        )
        .await?;
        Ok(())
    })
    .await
}
