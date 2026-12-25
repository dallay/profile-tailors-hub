use super::publishing::Scope;
use crate::{
    models::User,
    publishing::transfer::{self, Ask, Decided, Verdict},
};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response, StatusCode},
    routing::Params,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Request {
    workspace: uuid::Uuid,
    transfer: uuid::Uuid,
}

impl Request {
    pub(super) fn split(self) -> (Scope, uuid::Uuid) {
        (
            Scope {
                workspace: self.workspace,
            },
            self.transfer,
        )
    }
}

pub(crate) async fn index(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
) -> laravel::Result<Response> {
    Ok(Json(transfer::overview(scope.author(&user)).await?).into_response())
}

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Json(input): Json<Ask>,
) -> laravel::Result<Response> {
    Ok(Json(transfer::ask(scope.author(&user), input).await?).into_response())
}

pub(crate) async fn update(
    Authenticated(user): Authenticated<User>,
    Params(request): Params<Request>,
    Json(input): Json<Verdict>,
) -> laravel::Result<Response> {
    let (scope, id) = request.split();
    Ok(match transfer::decide(scope.author(&user), id, input).await? {
        Decided::Done(asked) => Json(asked).into_response(),
        // The request keeps waiting; the body says what blocks it.
        Decided::Blocked(preview) => {
            let mut response = Json(serde_json::json!({ "preview": preview })).into_response();
            *response.status_mut() = StatusCode::CONFLICT;
            response
        }
    })
}
