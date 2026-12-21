use super::newsletters::Scope;
use crate::{models::User, newsletters};
use laravel::{auth::Authenticated, http::Redirect, prelude::Valid, routing::Params};

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Valid(input): Valid<newsletters::publications::NewPublication>,
) -> laravel::Result<Redirect> {
    let publication = newsletters::publications::create(scope.workspace, user.id, input).await?;
    Ok(Redirect::to(newsletters::list_url(
        scope.workspace,
        Some(publication),
        None,
        1,
        1,
        "issues",
    )))
}
