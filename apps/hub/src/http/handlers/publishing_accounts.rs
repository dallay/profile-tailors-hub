use super::publishing::Scope;
use crate::{models::User, publishing::accounts::Change};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    routing::Params,
};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub(crate) struct Request {
    workspace: uuid::Uuid,
    account: uuid::Uuid,
}

impl Request {
    pub(super) fn split(self) -> (Scope, uuid::Uuid) {
        (
            Scope {
                workspace: self.workspace,
            },
            self.account,
        )
    }
}

/// Changes who may publish through a shared account.
pub(crate) async fn update(
    Authenticated(user): Authenticated<User>,
    Params(request): Params<Request>,
    Json(input): Json<Change>,
) -> laravel::Result<Response> {
    let (scope, id) = request.split();
    scope.author(&user).update_account(id, input).await?;
    Ok(Json(json!({})).into_response())
}

/// Disconnects an account and cancels what was waiting to go out through it.
pub(crate) async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(request): Params<Request>,
) -> laravel::Result<Response> {
    let (scope, id) = request.split();
    scope.author(&user).remove_account(id).await?;
    Ok(Json(json!({})).into_response())
}
