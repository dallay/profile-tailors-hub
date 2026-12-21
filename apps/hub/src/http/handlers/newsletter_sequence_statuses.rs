use super::newsletters::{Item, NewsletterPages};
use crate::{models::User, newsletters::sequences};
use laravel::{
    auth::Authenticated,
    http::Redirect,
    prelude::{Query, Valid},
    routing::Params,
};

pub(crate) async fn update(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
    Valid(input): Valid<sequences::StatusInput>,
) -> laravel::Result<Redirect> {
    let publication = pages.publication_id.ok_or_else(|| laravel::abort(404))?;
    sequences::update_status(item.workspace, user.id, Some(publication), item.id, input).await?;
    Ok(Redirect::to(format!(
        "/w/{}/newsletters?publicationId={publication}&tab=workflows&sequenceId={}",
        item.workspace, item.id
    )))
}
