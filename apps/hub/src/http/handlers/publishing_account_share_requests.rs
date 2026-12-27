use super::publishing::Scope;
use crate::{
    models::User,
    publishing::account_shares::{self, Verdict},
};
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
    request: uuid::Uuid,
}

impl Request {
    fn split(self) -> (Scope, uuid::Uuid) {
        (
            Scope {
                workspace: self.workspace,
            },
            self.request,
        )
    }
}

/// The requests to share an account that the caller may see.
pub(crate) async fn index(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
) -> laravel::Result<Response> {
    Ok(Json(account_shares::list(scope.author(&user)).await?).into_response())
}

/// An owner approves or rejects a waiting request.
pub(crate) async fn update(
    Authenticated(user): Authenticated<User>,
    Params(request): Params<Request>,
    Json(verdict): Json<Verdict>,
) -> laravel::Result<Response> {
    let (scope, id) = request.split();
    let status = account_shares::decide(scope.author(&user), id, verdict).await?;
    Ok(Json(json!({ "status": status })).into_response())
}

/// The requester withdraws a waiting request.
pub(crate) async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(request): Params<Request>,
) -> laravel::Result<Response> {
    let (scope, id) = request.split();
    account_shares::withdraw(scope.author(&user), id).await?;
    Ok(Json(json!({ "status": "withdrawn" })).into_response())
}
