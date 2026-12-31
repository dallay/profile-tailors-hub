use crate::{ideas::tags, models::User};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    prelude::Valid,
    routing::Params,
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
    tag: uuid::Uuid,
}

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Valid(input): Valid<tags::NewTag>,
) -> laravel::Result<Response> {
    let id = tags::create(scope.workspace, user.id, input).await?;
    Ok(Json(json!({ "id": id })).into_response())
}

pub(crate) async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
) -> laravel::Result<Response> {
    tags::delete(item.workspace, user.id, item.tag).await?;
    Ok(Json(json!({})).into_response())
}
