use crate::{ideas::placement, models::User};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    prelude::Valid,
    routing::Params,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Item {
    workspace: uuid::Uuid,
    idea: uuid::Uuid,
}

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Valid(input): Valid<placement::Placement>,
) -> laravel::Result<Response> {
    placement::place(item.workspace, user.id, item.idea, input).await?;
    Ok(Json(serde_json::json!({})).into_response())
}
