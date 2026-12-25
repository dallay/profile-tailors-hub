use super::publishing_transfers::Request;
use crate::{
    models::User,
    publishing::transfer::{self, Undo},
};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    routing::Params,
};

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(request): Params<Request>,
    Json(input): Json<Undo>,
) -> laravel::Result<Response> {
    let (scope, id) = request.split();
    Ok(Json(transfer::undo(scope.author(&user), id, input).await?).into_response())
}
