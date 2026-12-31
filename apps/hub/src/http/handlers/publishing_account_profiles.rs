use super::publishing_accounts::Request;
use crate::models::User;
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response, StatusCode},
    routing::Params,
};

/// Asks for an early look at an account's name and picture, as when its picture no longer loads.
/// The page never waits for the provider: the scheduled refresh reads it.
pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(request): Params<Request>,
) -> laravel::Result<Response> {
    let (scope, id) = request.split();
    scope.author(&user).refresh_account_profile(id).await?;
    Ok((StatusCode::ACCEPTED, Json(serde_json::json!({}))).into_response())
}
