use crate::{ideas::feeds, models::User};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    routing::Params,
};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub(crate) struct Scope {
    workspace: uuid::Uuid,
    item: uuid::Uuid,
}

/// Copies an article's image into the media library, for the idea being written from it.
pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
) -> laravel::Result<Response> {
    let id = feeds::import_image(scope.workspace, user.id, scope.item).await?;
    Ok(Json(json!({ "id": id })).into_response())
}
