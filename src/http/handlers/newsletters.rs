use super::workspaces::SELECTED;
use crate::{models::User, newsletters, workspaces::laravel_adapter};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Response},
    inertia::{self, props},
    prelude::*,
    routing::Params,
    session::Session,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct NewsletterFeedback {
    kind: &'static str,
    code: &'static str,
}

fn redirect_with_feedback(code: &'static str) -> laravel::Result<Response> {
    inertia::flash("newsletter", NewsletterFeedback { kind: "success", code })?;
    Ok(Redirect::back().into_response())
}

#[derive(Deserialize)]
pub(crate) struct Scope {
    workspace: u64,
}
#[derive(Deserialize)]
pub(crate) struct Item {
    workspace: u64,
    id: u64,
}
#[laravel::query]
pub(crate) struct NewsletterPages {
    subscribers_page: Option<u64>,
    campaigns_page: Option<u64>,
}

pub(crate) async fn index(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(pages): Query<NewsletterPages>,
    session: Session,
) -> laravel::Result<Response> {
    let spaces = laravel_adapter::list(user.id).await?;
    let active = spaces
        .iter()
        .find(|space| space.id == scope.workspace)
        .ok_or_else(|| laravel::abort(404))?;
    let (subscribers, campaigns) = newsletters::list(
        scope.workspace,
        user.id,
        pages.subscribers_page.unwrap_or(1),
        pages.campaigns_page.unwrap_or(1),
    )
    .await?;
    session.put(SELECTED, scope.workspace);
    Ok(inertia::render("Newsletters",props!{activeWorkspace=>active,workspaces=>&spaces,mailDriver=>laravel::config().mail.default.clone(),subscribers=>subscribers,campaigns=>campaigns}).into_response())
}
pub(crate) async fn subscribe(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Valid(input): Valid<newsletters::NewSubscriber>,
) -> laravel::Result<Response> {
    newsletters::subscribe(scope.workspace, user.id, input).await?;
    redirect_with_feedback("subscriber_added")
}
pub(crate) async fn suppress(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
) -> laravel::Result<Response> {
    newsletters::suppress(item.workspace, user.id, item.id).await?;
    redirect_with_feedback("subscriber_unsubscribed")
}
pub(crate) async fn create(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Valid(input): Valid<newsletters::Draft>,
) -> laravel::Result<Response> {
    newsletters::save(scope.workspace, user.id, None, input).await?;
    redirect_with_feedback("campaign_saved")
}
pub(crate) async fn update(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Valid(input): Valid<newsletters::Draft>,
) -> laravel::Result<Response> {
    newsletters::save(item.workspace, user.id, Some(item.id), input).await?;
    redirect_with_feedback("campaign_saved")
}

#[derive(Deserialize)]
pub(crate) struct Token {
    token: String,
}
pub(crate) async fn unsubscribe_form(Params(token): Params<Token>) -> laravel::Result<Response> {
    Ok(inertia::render("NewsletterUnsubscribe", props! {token=>token.token})
        .into_response()
        .with_header("referrer-policy", "no-referrer")
        .with_header("cache-control", "no-store"))
}
pub(crate) async fn unsubscribe(Params(token): Params<Token>) -> laravel::Result<Response> {
    newsletters::unsubscribe::apply(&token.token).await?;
    redirect_with_feedback("unsubscribed")
}

pub(crate) async fn subscribe_form(Params(scope): Params<Scope>) -> laravel::Result<Response> {
    Ok(inertia::render(
        "NewsletterPublic",
        props! {mode=>"subscribe",value=>scope.workspace.to_string()},
    )
    .into_response())
}
pub(crate) async fn public_subscribe(
    Params(scope): Params<Scope>,
    Valid(input): Valid<newsletters::public::Request>,
) -> laravel::Result<Response> {
    newsletters::infrastructure::request_subscription(scope.workspace, input).await?;
    redirect_with_feedback("subscription_requested")
}
pub(crate) async fn confirm_form(Params(token): Params<Token>) -> laravel::Result<Response> {
    Ok(
        inertia::render("NewsletterPublic", props! {mode=>"confirm",value=>token.token})
            .into_response()
            .with_header("referrer-policy", "no-referrer")
            .with_header("cache-control", "no-store"),
    )
}
pub(crate) async fn confirm(Params(token): Params<Token>) -> laravel::Result<Response> {
    newsletters::public::confirm(&token.token).await?;
    redirect_with_feedback("subscription_confirmed")
}

pub(crate) async fn send(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Valid(input): Valid<newsletters::SendCampaign>,
) -> laravel::Result<Response> {
    newsletters::queue_campaign(item.workspace, user.id, item.id, input).await?;
    redirect_with_feedback("campaign_queued")
}
