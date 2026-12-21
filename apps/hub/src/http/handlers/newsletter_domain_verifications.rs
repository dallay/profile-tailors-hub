use super::newsletters::{self as newsletter_handlers, Item, NewsletterPages};
use crate::{models::User, newsletters::domains};
use laravel::{auth::Authenticated, http::Response, prelude::*, routing::Params};

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
    request: Request,
) -> laravel::Result<Response> {
    let result = domains::refresh(item.workspace, user.id, item.id, true).await;
    newsletter_handlers::feedback(&request, result, Some(item.workspace), Some(pages), "domain_verified")
}

pub(crate) async fn update(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
    request: Request,
) -> laravel::Result<Response> {
    let result = domains::refresh(item.workspace, user.id, item.id, false).await;
    newsletter_handlers::feedback(&request, result, Some(item.workspace), Some(pages), "domain_refreshed")
}
