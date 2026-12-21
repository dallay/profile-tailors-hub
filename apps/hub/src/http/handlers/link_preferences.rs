use crate::{links::preferences, models::User};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    prelude::Valid,
    routing::Params,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Scope {
    workspace: u64,
}

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Valid(input): Valid<preferences::Input>,
) -> laravel::Result<Response> {
    preferences::save(scope.workspace, user.id, input).await?;
    Ok(Json(serde_json::json!({})).into_response())
}
