use super::workspaces::SELECTED;
use crate::{
    ideas::{board, feeds},
    models::User,
    workspaces::laravel_adapter,
};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    inertia::{self, props},
    prelude::*,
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
    feed: uuid::Uuid,
}

#[laravel::query]
pub(crate) struct Filter {
    feed: Option<uuid::Uuid>,
}

pub(crate) async fn index(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(filter): Query<Filter>,
    session: Session,
) -> laravel::Result<Response> {
    let spaces = laravel_adapter::list(user.id).await?;
    let active = spaces
        .iter()
        .find(|space| space.id == scope.workspace)
        .ok_or_else(|| laravel::abort(404))?;
    let reading = feeds::list(scope.workspace, user.id, filter.feed).await?;
    let labels = board::labels(scope.workspace, user.id).await?;
    session.put(SELECTED, scope.workspace);
    Ok(inertia::render(
        "ideas/Feeds",
        props! {
            activeWorkspace=>active,workspaces=>&spaces,csrfToken=>laravel::session::csrf_token()?,reading=>reading,labels=>labels,unsplash=>crate::media::unsplash::enabled(),
        },
    )
    .into_response()
    .with_header("cache-control", "private, no-store"))
}

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Valid(input): Valid<feeds::NewFeed>,
) -> laravel::Result<Response> {
    let id = feeds::follow(scope.workspace, user.id, input).await?;
    Ok(Json(json!({ "id": id })).into_response())
}

pub(crate) async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
) -> laravel::Result<Response> {
    feeds::unfollow(item.workspace, user.id, item.feed).await?;
    Ok(Json(json!({})).into_response())
}
