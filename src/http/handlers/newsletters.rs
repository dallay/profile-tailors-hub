use super::workspaces::SELECTED;
use crate::{models::User, newsletters, workspaces::laravel_adapter};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    inertia::{self, props},
    prelude::*,
    routing::Params,
    session::Session,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Scope {
    workspace: u64,
}
#[derive(Deserialize)]
pub(crate) struct Item {
    workspace: u64,
    id: u64,
}

pub(crate) async fn index(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    session: Session,
) -> laravel::Result<Response> {
    let spaces = laravel_adapter::list(user.id).await?;
    let active = spaces
        .iter()
        .find(|space| space.id == scope.workspace)
        .ok_or_else(|| laravel::abort(404))?;
    let (subscribers, campaigns) = newsletters::list(scope.workspace, user.id).await?;
    session.put(SELECTED, scope.workspace);
    Ok(inertia::render("Newsletters",props!{activeWorkspace=>active,workspaces=>&spaces,accountName=>user.name,csrfToken=>laravel::session::csrf_token()?,mailDriver=>laravel::config().mail.default.clone(),subscribers=>subscribers,campaigns=>campaigns}).into_response())
}
pub(crate) async fn subscribe(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Valid(input): Valid<newsletters::NewSubscriber>,
) -> laravel::Result<Response> {
    newsletters::subscribe(scope.workspace, user.id, input).await?;
    Ok(Json(serde_json::json!({})).into_response())
}
pub(crate) async fn suppress(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
) -> laravel::Result<Response> {
    newsletters::suppress(item.workspace, user.id, item.id).await?;
    Ok(Json(serde_json::json!({})).into_response())
}
pub(crate) async fn create(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Valid(input): Valid<newsletters::Draft>,
) -> laravel::Result<Response> {
    newsletters::save(scope.workspace, user.id, None, input).await?;
    Ok(Json(serde_json::json!({})).into_response())
}
pub(crate) async fn update(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Valid(input): Valid<newsletters::Draft>,
) -> laravel::Result<Response> {
    newsletters::save(item.workspace, user.id, Some(item.id), input).await?;
    Ok(Json(serde_json::json!({})).into_response())
}

#[derive(Deserialize)]
pub(crate) struct Token {
    token: String,
}
pub(crate) async fn unsubscribe_form(Params(token): Params<Token>) -> laravel::Result<Response> {
    Ok(inertia::render(
        "NewsletterUnsubscribe",
        props! {token=>token.token,csrfToken=>laravel::session::csrf_token()?},
    )
    .into_response()
    .with_header("referrer-policy", "no-referrer")
    .with_header("cache-control", "no-store"))
}
pub(crate) async fn unsubscribe(Params(token): Params<Token>) -> laravel::Result<Response> {
    newsletters::unsubscribe::apply(&token.token).await?;
    Ok(Json(serde_json::json!({"unsubscribed":true})).into_response())
}

pub(crate) async fn subscribe_form(Params(scope): Params<Scope>) -> laravel::Result<Response> {
    Ok(inertia::render(
        "NewsletterPublic",
        props! {mode=>"subscribe",value=>scope.workspace.to_string(),csrfToken=>laravel::session::csrf_token()?},
    )
    .into_response())
}
pub(crate) async fn public_subscribe(
    Params(scope): Params<Scope>,
    Valid(input): Valid<newsletters::public::Request>,
) -> laravel::Result<Response> {
    newsletters::infrastructure::request_subscription(scope.workspace, input).await?;
    Ok(Json(serde_json::json!({"accepted":true})).into_response())
}
pub(crate) async fn confirm_form(Params(token): Params<Token>) -> laravel::Result<Response> {
    Ok(inertia::render(
        "NewsletterPublic",
        props! {mode=>"confirm",value=>token.token,csrfToken=>laravel::session::csrf_token()?},
    )
    .into_response()
    .with_header("referrer-policy", "no-referrer")
    .with_header("cache-control", "no-store"))
}
pub(crate) async fn confirm(Params(token): Params<Token>) -> laravel::Result<Response> {
    newsletters::public::confirm(&token.token).await?;
    Ok(Json(serde_json::json!({"confirmed":true})).into_response())
}

pub(crate) async fn send(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Valid(input): Valid<newsletters::SendCampaign>,
) -> laravel::Result<Response> {
    newsletters::queue_campaign(item.workspace, user.id, item.id, input).await?;
    Ok(Json(serde_json::json!({"queued":true})).into_response())
}
