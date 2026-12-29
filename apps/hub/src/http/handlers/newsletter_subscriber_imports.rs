use crate::{models::User, newsletters};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response, StatusCode},
    prelude::*,
    routing::Params,
};

use super::newsletters::{Item, NewsletterPages, Scope};

pub(crate) async fn index(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(pages): Query<NewsletterPages>,
) -> laravel::Result<Response> {
    let jobs = newsletters::imports::list(scope.workspace, user.id, pages.publication_id).await?;
    Ok(Json(serde_json::json!({ "imports": jobs }))
        .into_response()
        .with_header("cache-control", "private, no-store"))
}

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(pages): Query<NewsletterPages>,
    request: Request,
) -> laravel::Result<Response> {
    let job = newsletters::imports::commit(
        scope.workspace,
        user.id,
        pages.publication_id,
        request.validate().await?,
    )
    .await?;
    Ok((StatusCode::ACCEPTED, Json(job))
        .into_response()
        .with_header("cache-control", "private, no-store"))
}

pub(crate) async fn show(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
) -> laravel::Result<Response> {
    let job = newsletters::imports::show(item.workspace, user.id, pages.publication_id, item.id).await?;
    Ok(Json(job)
        .into_response()
        .with_header("cache-control", "private, no-store"))
}
