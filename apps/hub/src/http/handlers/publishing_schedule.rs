use super::publishing::{Channel, Scope};
use crate::{models::User, publishing::schedule::Input};
use laravel::{
    auth::Authenticated,
    http::Redirect,
    prelude::{Query, Valid},
    routing::Params,
};

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(channel): Query<Channel>,
    Valid(input): Valid<Input>,
) -> laravel::Result<Redirect> {
    let author = channel.author(scope, &user)?;
    let redirect = format!(
        "/w/{}/publishing?view=preferences&network={}",
        author.workspace,
        author.network()
    );
    author.save_schedule(input).await?;
    Ok(Redirect::to(redirect))
}
