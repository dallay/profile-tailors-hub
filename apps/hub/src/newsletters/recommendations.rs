use laravel::{
    db::{self, FromRow, Transaction},
    validation::invalid,
};
use serde::Serialize;
use url::Url;

#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Recommendation {
    pub id: uuid::Uuid,
    pub name: String,
    pub url: String,
    pub description: String,
    pub enabled: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct NewRecommendation {
    #[validate(required, max_length(120))]
    name: String,
    #[validate(required, max_length(2048))]
    url: String,
    #[validate(max_length(500))]
    description: String,
}

pub(crate) async fn list(tx: &mut Transaction<'_>, publication: uuid::Uuid) -> laravel::Result<Vec<Recommendation>> {
    tx.query(
        "SELECT id,name,url,description,enabled FROM newsletter_recommendations
         WHERE publication_id=$1 ORDER BY id LIMIT 100",
    )
    .bind(publication)
    .select_as::<Recommendation>()
    .await
}

pub(crate) async fn public_list(
    tx: &mut Transaction<'_>,
    publication: uuid::Uuid,
) -> laravel::Result<Vec<Recommendation>> {
    tx.query(
        "SELECT id,name,url,description,enabled FROM newsletter_recommendations
         WHERE publication_id=$1 AND enabled=true ORDER BY position,id LIMIT 20",
    )
    .bind(publication)
    .select_as::<Recommendation>()
    .await
}

pub(crate) async fn create(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
    input: NewRecommendation,
) -> laravel::Result<uuid::Uuid> {
    let name = input.name.trim().to_owned();
    let description = input.description.trim().to_owned();
    let url = match Url::parse(input.url.trim()) {
        Ok(url)
            if url.scheme() == "https"
                && url.username().is_empty()
                && url.password().is_none()
                && url.host_str().is_some() =>
        {
            url.to_string()
        }
        _ => invalid!(url => "Enter a valid HTTPS recommendation URL."),
    };
    if name.is_empty() || name.chars().any(char::is_control) || description.chars().any(char::is_control) {
        invalid!(name => "Enter valid recommendation details.");
    }
    db::transaction(async move |tx| {
        super::authorize_owner(tx, workspace, user).await?;
        let publication = super::publications::resolve(tx, workspace, publication_id).await?;
        let now = laravel::now().timestamp().as_second();
        let row = tx
            .query(
                "INSERT INTO newsletter_recommendations(workspace_id,publication_id,name,url,description,enabled,created_at,updated_at)
                 VALUES($1,$2,$3,$4,$5,true,$6,$6) ON CONFLICT DO NOTHING RETURNING id",
            )
            .bind(workspace)
            .bind(publication.id)
            .bind(name)
            .bind(url)
            .bind(description)
            .bind(now)
            .select_one()
            .await?;
        let Some(row) = row else { return Err(laravel::abort(409)) };
        let id = row.try_get("id")?;
        crate::outbox::enqueue(tx, &super::Changed { workspace_id: workspace, action: "newsletter_recommendation_created" }).await?;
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
        tx.query(
            "DELETE FROM newsletter_recommendations WHERE id=$1 AND workspace_id=$2 AND publication_id=$3 RETURNING id",
        )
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
                action: "newsletter_recommendation_deleted",
            },
        )
        .await?;
        Ok(())
    })
    .await
}
