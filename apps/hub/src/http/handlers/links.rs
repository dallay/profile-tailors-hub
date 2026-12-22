use super::workspaces::SELECTED;
use crate::{
    config::services::Links,
    links::{
        analytics, application, collections,
        domain::{LinkError, LinkInput},
        domains,
        infrastructure::PostgresLinkStore,
    },
    models::User,
    workspaces::laravel_adapter,
};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    inertia::{self, props},
    prelude::Query,
    routing::Params,
    session::Session,
};
use serde::Deserialize;

#[laravel::query]
#[derive(Default)]
pub(crate) struct Page {
    view: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct Scope {
    workspace: uuid::Uuid,
}
#[derive(Deserialize)]
pub(crate) struct Item {
    workspace: uuid::Uuid,
    link: uuid::Uuid,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Input {
    slug: Option<String>,
    destination: Option<String>,
    expires_at: Option<i64>,
    collection_id: Option<uuid::Uuid>,
    action: Option<String>,
    revision: Option<i64>,
}

impl From<Input> for LinkInput {
    fn from(input: Input) -> Self {
        Self {
            slug: input.slug,
            destination: input.destination,
            expires_at: input.expires_at,
            collection_id: input.collection_id,
            action: input.action,
            revision: input.revision,
        }
    }
}

fn http_error(error: LinkError) -> laravel::Error {
    match error {
        LinkError::Invalid => laravel::abort(422),
        LinkError::NotFound => laravel::abort(404),
        LinkError::Conflict => laravel::abort(409),
    }
}

pub(crate) async fn index(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(page): Query<Page>,
    session: Session,
) -> laravel::Result<Response> {
    let spaces = laravel_adapter::list(user.id).await?;
    let active = spaces
        .iter()
        .find(|s| s.id == scope.workspace)
        .ok_or_else(|| laravel::abort(404))?;
    let links = application::list(&PostgresLinkStore, scope.workspace, user.id).await?;
    let (analytics, top_links) = analytics::summarize(scope.workspace, laravel::now().timestamp().as_second()).await?;
    let collections = collections::list(scope.workspace).await?;
    let domains = domains::list(scope.workspace, user.id).await?;
    session.put(SELECTED, scope.workspace);
    let config = laravel::config();
    let global_public_url = config.section::<Links>().public_url.clone();
    let cname_target = global_public_url.as_deref().and_then(application::host_from_url);
    let default_domain_id = crate::links::preferences::default_domain_id(scope.workspace).await?;
    let public_url = default_domain_id
        .and_then(|id| {
            domains
                .iter()
                .find(|domain| domain.id == id && domain.status == "verified")
        })
        .map(|domain| format!("https://{}", domain.name))
        .or(global_public_url);
    let view = match page.view.as_deref() {
        Some("domains") | Some("collections") | Some("preferences") | Some("analytics") => {
            page.view.as_deref().unwrap_or("short-links")
        }
        _ => "short-links",
    };
    Ok(inertia::render(
        "Links",
        props! {activeWorkspace=>active,workspaces=>&spaces,csrfToken=>laravel::session::csrf_token()?,links=>links,collections=>collections,domains=>domains,publicUrl=>public_url,cnameTarget=>cname_target,defaultDomainId=>default_domain_id,analytics=>analytics,topLinks=>top_links,view=>view},
    )
    .into_response())
}
pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Json(input): Json<Input>,
) -> laravel::Result<Response> {
    application::save(
        &PostgresLinkStore,
        scope.workspace,
        user.id,
        None,
        input.into(),
        laravel::now().timestamp().as_second(),
    )
    .await?
    .map_err(http_error)?;
    Ok(Json(serde_json::json!({})).into_response())
}
pub(crate) async fn update(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Json(input): Json<Input>,
) -> laravel::Result<Response> {
    application::save(
        &PostgresLinkStore,
        item.workspace,
        user.id,
        Some(item.link),
        input.into(),
        laravel::now().timestamp().as_second(),
    )
    .await?
    .map_err(http_error)?;
    Ok(Json(serde_json::json!({})).into_response())
}
