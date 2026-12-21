use super::newsletters::{self as newsletter_handlers, Item, NewsletterPages, Scope};
use crate::{models::User, newsletters::domains};
use laravel::{auth::Authenticated, http::Redirect, prelude::*, routing::Params};

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(pages): Query<NewsletterPages>,
    Valid(input): Valid<domains::NewDomain>,
) -> laravel::Result<Redirect> {
    domains::create(scope.workspace, user.id, input).await?;
    Ok(Redirect::to(crate::newsletters::list_url(
        scope.workspace,
        pages.publication_id,
        None,
        pages.subscribers_page.unwrap_or(1),
        pages.campaigns_page.unwrap_or(1),
        "domains",
    )))
}

pub(crate) async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
    request: Request,
) -> laravel::Result<Response> {
    let result = domains::delete(item.workspace, user.id, item.id).await;
    newsletter_handlers::feedback(&request, result, Some(item.workspace), Some(pages), "domain_deleted")
}
