use super::newsletters::{Item, NewsletterPages, Scope};
use crate::{models::User, newsletters};
use laravel::{auth::Authenticated, http::Redirect, prelude::*, routing::Params};

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(pages): Query<NewsletterPages>,
    Valid(input): Valid<newsletters::segments::NewSegment>,
) -> laravel::Result<Redirect> {
    newsletters::segments::create(scope.workspace, user.id, pages.publication_id, input).await?;
    Ok(Redirect::to(newsletters::list_url(
        scope.workspace,
        pages.publication_id,
        None,
        pages.subscribers_page.unwrap_or(1),
        pages.campaigns_page.unwrap_or(1),
        "segments",
    )))
}

pub(crate) async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
) -> laravel::Result<Redirect> {
    newsletters::segments::delete(item.workspace, user.id, pages.publication_id, item.id).await?;
    Ok(Redirect::to(newsletters::list_url(
        item.workspace,
        pages.publication_id,
        None,
        pages.subscribers_page.unwrap_or(1),
        pages.campaigns_page.unwrap_or(1),
        "segments",
    )))
}
