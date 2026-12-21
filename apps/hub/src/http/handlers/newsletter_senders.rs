use super::newsletters::{Item, NewsletterPages};
use crate::{models::User, newsletters::senders};
use laravel::{auth::Authenticated, http::Redirect, prelude::*, routing::Params};

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
    Valid(input): Valid<senders::SenderInput>,
) -> laravel::Result<Redirect> {
    senders::save(item.workspace, user.id, item.id, input).await?;
    Ok(Redirect::to(crate::newsletters::list_url(
        item.workspace,
        Some(item.id),
        None,
        pages.subscribers_page.unwrap_or(1),
        pages.campaigns_page.unwrap_or(1),
        "sending",
    )))
}
