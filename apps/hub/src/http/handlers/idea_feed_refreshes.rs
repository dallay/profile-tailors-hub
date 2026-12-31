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
}

/// Reads the workspace's feeds again now, skipping any read in the last minute.
pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
) -> laravel::Result<Response> {
    let refreshed = feeds::refresh_workspace(scope.workspace, user.id).await?;
    Ok(Json(json!({ "refreshed": refreshed })).into_response())
}
