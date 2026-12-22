use crate::{links::domains, models::User};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    routing::Params,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Item {
    workspace: uuid::Uuid,
    domain: uuid::Uuid,
}

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
) -> laravel::Result<Response> {
    let verified = domains::verify_with(&domains::SystemTxtResolver, item.workspace, user.id, item.domain).await?;
    Ok(Json(serde_json::json!({"verified":verified})).into_response())
}
