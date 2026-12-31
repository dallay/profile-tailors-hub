use super::newsletters::{Item, NewsletterPages, Scope};
use crate::{models::User, newsletters};
use laravel::{
    http::{IntoResponse, Json, Response},
    prelude::*,
    routing::Params,
};

pub(crate) async fn show(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
) -> laravel::Result<Response> {
    let template = newsletters::templates::find(item.workspace, user.id, pages.publication_id, item.id).await?;
    Ok(Json(template)
        .into_response()
        .with_header("cache-control", "private, no-store"))
}

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(pages): Query<NewsletterPages>,
    Valid(input): Valid<newsletters::templates::NewTemplate>,
) -> laravel::Result<Redirect> {
    newsletters::templates::create(scope.workspace, user.id, pages.publication_id, input).await?;
    Ok(Redirect::to(newsletters::list_url(
        scope.workspace,
        pages.publication_id,
        None,
        pages.subscribers_page.unwrap_or(1),
        pages.campaigns_page.unwrap_or(1),
        "templates",
    )))
}

pub(crate) async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
) -> laravel::Result<Redirect> {
    newsletters::templates::delete(item.workspace, user.id, pages.publication_id, item.id).await?;
    Ok(Redirect::to(newsletters::list_url(
        item.workspace,
        pages.publication_id,
        None,
        pages.subscribers_page.unwrap_or(1),
        pages.campaigns_page.unwrap_or(1),
        "templates",
    )))
}
