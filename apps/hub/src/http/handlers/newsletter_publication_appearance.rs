use super::newsletters::{Item, NewsletterPages};
use crate::{models::User, newsletters};
use laravel::{
    auth::Authenticated,
    http::Redirect,
    prelude::{Query, Valid},
    routing::Params,
};

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
    Valid(input): Valid<newsletters::publications::AppearanceInput>,
) -> laravel::Result<Redirect> {
    newsletters::publications::update_appearance(item.workspace, user.id, item.id, input).await?;
    Ok(Redirect::to(newsletters::list_url(
        item.workspace,
        Some(item.id),
        None,
        pages.subscribers_page.unwrap_or(1),
        pages.campaigns_page.unwrap_or(1),
        "appearance",
    )))
}
