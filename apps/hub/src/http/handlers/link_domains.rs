use crate::{links::domains, models::User};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    routing::Params,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Scope {
    workspace: u64,
}

#[derive(Deserialize)]
pub(crate) struct Item {
    workspace: u64,
    domain: u64,
}

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Json(input): Json<domains::NewDomain>,
) -> laravel::Result<Response> {
    let id = domains::create(scope.workspace, user.id, input).await?;
    Ok(Json(serde_json::json!({"id":id})).into_response())
}

pub(crate) async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
) -> laravel::Result<Response> {
    domains::delete(item.workspace, user.id, item.domain).await?;
    Ok(Json(serde_json::json!({})).into_response())
}
