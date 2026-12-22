use crate::{links::collections, models::User};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    routing::Params,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Scope {
    workspace: uuid::Uuid,
}

#[derive(Deserialize)]
pub(crate) struct Item {
    workspace: uuid::Uuid,
    collection: uuid::Uuid,
}

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Json(input): Json<collections::NewCollection>,
) -> laravel::Result<Response> {
    let id = collections::create(scope.workspace, user.id, input).await?;
    Ok(Json(serde_json::json!({"id":id})).into_response())
}

pub(crate) async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
) -> laravel::Result<Response> {
    collections::delete(item.workspace, user.id, item.collection).await?;
    Ok(Json(serde_json::json!({})).into_response())
}
