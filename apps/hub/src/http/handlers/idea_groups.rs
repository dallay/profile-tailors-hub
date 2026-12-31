use crate::{ideas::groups, models::User};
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
    group: uuid::Uuid,
}

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Valid(input): Valid<groups::GroupName>,
) -> laravel::Result<Response> {
    let id = groups::create(scope.workspace, user.id, input).await?;
    Ok(Json(json!({ "id": id })).into_response())
}

pub(crate) async fn update(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Valid(input): Valid<groups::GroupName>,
) -> laravel::Result<Response> {
    groups::rename(item.workspace, user.id, item.group, input).await?;
    Ok(Json(json!({})).into_response())
}

pub(crate) async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
) -> laravel::Result<Response> {
    groups::delete(item.workspace, user.id, item.group).await?;
    Ok(Json(json!({})).into_response())
}
