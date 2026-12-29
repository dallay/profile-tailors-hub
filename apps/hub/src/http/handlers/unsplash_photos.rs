use super::publishing::Scope;
use crate::{media::unsplash, models::User};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    prelude::*,
    routing::Params,
};

#[laravel::query]
pub(crate) struct Search {
    query: Option<String>,
    page: Option<u32>,
}

pub(crate) async fn index(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(search): Query<Search>,
) -> laravel::Result<Response> {
    let query = search.query.unwrap_or_default();
    if query.chars().count() > 100 {
        return Err(laravel::abort(422));
    }
    let photos = unsplash::search(scope.author(&user), &query, search.page.unwrap_or(1)).await?;
    Ok(Json(serde_json::json!({ "photos": photos }))
        .into_response()
        .with_header("cache-control", "private, no-store"))
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Import {
    #[validate(required, max_length(64))]
    id: String,
}

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Valid(input): Valid<Import>,
) -> laravel::Result<Response> {
    let id = unsplash::import(scope.author(&user), &input.id).await?;
    Ok(Json(serde_json::json!({ "id": id })).into_response())
}
