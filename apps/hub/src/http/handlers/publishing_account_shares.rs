use super::publishing_accounts::Request;
use crate::models::User;
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    routing::Params,
};
use serde_json::json;

/// Shares the caller's own private account with the workspace.
pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(request): Params<Request>,
) -> laravel::Result<Response> {
    let (scope, id) = request.split();
    scope.author(&user).share_account(id).await?;
    Ok(Json(json!({})).into_response())
}
