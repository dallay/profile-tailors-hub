use super::workspaces::SELECTED;
use crate::{
    config::services::Links,
    links::{
        application,
        domain::{LinkError, LinkInput},
        infrastructure::PostgresLinkStore,
    },
    models::User,
    workspaces::laravel_adapter,
};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    inertia::{self, props},
    routing::Params,
    session::Session,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Scope {
    workspace: u64,
}
#[derive(Deserialize)]
pub(crate) struct Item {
    workspace: u64,
    link: u64,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Input {
    slug: Option<String>,
    destination: Option<String>,
    expires_at: Option<i64>,
    action: Option<String>,
    revision: Option<i64>,
}

impl From<Input> for LinkInput {
    fn from(input: Input) -> Self {
        Self {
            slug: input.slug,
            destination: input.destination,
            expires_at: input.expires_at,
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
    session: Session,
) -> laravel::Result<Response> {
    let spaces = laravel_adapter::list(user.id).await?;
    let active = spaces
        .iter()
        .find(|s| s.id == scope.workspace)
        .ok_or_else(|| laravel::abort(404))?;
    let links = application::list(&PostgresLinkStore, scope.workspace, user.id).await?;
    session.put(SELECTED, scope.workspace);
    let config = laravel::config();
    let public_url = config.section::<Links>().public_url.clone();
    Ok(inertia::render("Links",props! {activeWorkspace=>active,workspaces=>&spaces,csrfToken=>laravel::session::csrf_token()?,links=>links,publicUrl=>public_url}).into_response())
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
