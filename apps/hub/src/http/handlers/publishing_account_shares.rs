use super::publishing_accounts::Request;
use crate::models::User;
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    routing::Params,
};

/// The caller consents to share their own private account: an owner's is shared now, a member's
/// waits for an owner (`status` says which).
pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(request): Params<Request>,
) -> laravel::Result<Response> {
    let (scope, id) = request.split();
    Ok(Json(scope.author(&user).share_account(id).await?).into_response())
}

/// Stops sharing an account: it becomes private to its connector again. Its connector or an owner
/// may ask.
pub(crate) async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(request): Params<Request>,
) -> laravel::Result<Response> {
    let (scope, id) = request.split();
    scope.author(&user).unshare_account(id).await?;
    Ok(Json(serde_json::json!({})).into_response())
}
