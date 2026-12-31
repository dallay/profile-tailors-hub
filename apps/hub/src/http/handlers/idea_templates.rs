use super::workspaces::SELECTED;
use crate::{ideas::templates, models::User, workspaces::laravel_adapter};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    inertia::{self, props},
    prelude::Valid,
    routing::Params,
    session::Session,
};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub(crate) struct Scope {
    workspace: uuid::Uuid,
}

#[derive(Deserialize)]
pub(crate) struct Item {
    workspace: uuid::Uuid,
    template: uuid::Uuid,
}

pub(crate) async fn index(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    session: Session,
) -> laravel::Result<Response> {
    let spaces = laravel_adapter::list(user.id).await?;
    let active = spaces
        .iter()
        .find(|space| space.id == scope.workspace)
        .ok_or_else(|| laravel::abort(404))?;
    let library = templates::list(scope.workspace, user.id).await?;
    session.put(SELECTED, scope.workspace);
    Ok(inertia::render(
        "ideas/Templates",
        props! {
            activeWorkspace=>active,workspaces=>&spaces,csrfToken=>laravel::session::csrf_token()?,library=>library,
        },
    )
    .into_response()
    .with_header("cache-control", "private, no-store"))
}

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Valid(input): Valid<templates::NewTemplate>,
) -> laravel::Result<Response> {
    let id = templates::create(scope.workspace, user.id, input).await?;
    Ok(Json(json!({ "id": id })).into_response())
}

pub(crate) async fn update(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Valid(input): Valid<templates::TemplateChange>,
) -> laravel::Result<Response> {
    let revision = templates::update(item.workspace, user.id, item.template, input).await?;
    Ok(Json(json!({ "revision": revision })).into_response())
}

pub(crate) async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
) -> laravel::Result<Response> {
    templates::delete(item.workspace, user.id, item.template).await?;
    Ok(Json(json!({})).into_response())
}
