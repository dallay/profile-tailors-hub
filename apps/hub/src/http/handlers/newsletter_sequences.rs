use super::newsletters::{NewsletterPages, Scope};
use crate::{models::User, newsletters::sequences};
use laravel::{
    auth::Authenticated,
    http::Redirect,
    prelude::{Query, Valid},
    routing::Params,
};

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(pages): Query<NewsletterPages>,
    Valid(input): Valid<sequences::NewSequence>,
) -> laravel::Result<Redirect> {
    let sequence = sequences::create(scope.workspace, user.id, pages.publication_id, input).await?;
    Ok(Redirect::to(format!(
        "/w/{}/newsletters?publicationId={}&tab=sequences&sequenceId={sequence}",
        scope.workspace,
        pages.publication_id.ok_or_else(|| laravel::abort(404))?
    )))
}
