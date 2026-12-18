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
pub struct Scope {
    workspace: u64,
}
#[derive(Deserialize)]
pub struct Item {
    workspace: u64,
    id: u64,
}

#[laravel::query]
pub struct Pages {
    #[serde(default)]
    subscribers: u32,
    #[serde(default)]
    campaigns: u32,
}

pub async fn index(
    Query(pages): Query<Pages>,
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    session: Session,
) -> laravel::Result<Response> {
    let spaces = laravel_adapter::list(user.id).await?;
    let active = spaces
        .iter()
        .find(|space| space.id == scope.workspace)
        .ok_or_else(|| laravel::abort(404))?;
    let (mut subscribers, mut campaigns) =
        newsletters::list(scope.workspace, user.id, pages.subscribers, pages.campaigns).await?;
    let more_subscribers = subscribers.len() > 50;
    let more_campaigns = campaigns.len() > 50;
    subscribers.truncate(50);
    campaigns.truncate(50);
    session.put(SELECTED, scope.workspace);
    Ok(inertia::render(
        "Newsletters",
        props! {
            activeWorkspace => active,
            workspaces => &spaces,
            csrfToken => laravel::session::csrf_token()?,
            mailDriver => laravel::config().mail.default.clone(),
            subscribers => subscribers,
            campaigns => campaigns,
            subscriberPage => pages.subscribers,
            campaignPage => pages.campaigns,
            moreSubscribers => more_subscribers,
            moreCampaigns => more_campaigns,
        },
    )
    .into_response())
}
#[derive(serde::Serialize)]
#[serde(rename_all = "lowercase")]
enum Notice {
    Added,
    Removed,
    Saved,
    Queued,
    Accepted,
    Confirmed,
    Unsubscribed,
}

fn feedback(
    request: &Request,
    result: laravel::Result<()>,
    workspace: Option<u64>,
    status: Notice,
) -> laravel::Result<Response> {
    if request.header("x-inertia").is_none() {
        result?;
        let json = match status {
            Notice::Added | Notice::Removed | Notice::Saved => serde_json::json!({}),
            Notice::Queued => serde_json::json!({"queued":true}),
            Notice::Accepted => serde_json::json!({"accepted":true}),
            Notice::Confirmed => serde_json::json!({"confirmed":true}),
            Notice::Unsubscribed => serde_json::json!({"unsubscribed":true}),
        };
        return Ok(Json(json).into_response());
    }
    if let Err(error) = result {
        let message = match error.status().as_u16() {
            409 => "Already exists or changed. Refresh before trying again. Unsubscribed contacts stay suppressed.",
            422 => "Check the fields and try again.",
            404 if workspace.is_none() => "This link is invalid or has expired.",
            _ => return Err(error),
        };
        return Err(laravel::validation::InvalidInput::new()
            .with("newsletter", message)
            .into());
    }
    inertia::flash("newsletter", status)?;
    let target = match workspace {
        Some(id) => route!(index, id)?,
        None => request.path().to_owned(),
    };
    Ok(Redirect::to(target).into_response())
}

pub async fn subscribe(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    request: Request,
) -> laravel::Result<Response> {
    let result = newsletters::subscribe(scope.workspace, user.id, request.validate().await?).await;
    feedback(&request, result, Some(scope.workspace), Notice::Added)
}
pub(crate) async fn suppress(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    request: Request,
) -> laravel::Result<Response> {
    let result = newsletters::suppress(item.workspace, user.id, item.id).await;
    feedback(&request, result, Some(item.workspace), Notice::Removed)
}
pub async fn create(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    request: Request,
) -> laravel::Result<Response> {
    let result = newsletters::save(scope.workspace, user.id, None, request.validate().await?).await;
    feedback(&request, result, Some(scope.workspace), Notice::Saved)
}
pub(crate) async fn update(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    request: Request,
) -> laravel::Result<Response> {
    let result = newsletters::save(item.workspace, user.id, Some(item.id), request.validate().await?).await;
    feedback(&request, result, Some(item.workspace), Notice::Saved)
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
pub(crate) async fn unsubscribe(Params(token): Params<Token>, request: Request) -> laravel::Result<Response> {
    let result = newsletters::unsubscribe::apply(&token.token).await;
    feedback(&request, result, None, Notice::Unsubscribed)
}

pub(crate) async fn subscribe_form(Params(scope): Params<Scope>) -> laravel::Result<Response> {
    Ok(inertia::render(
        "NewsletterPublic",
        props! {mode=>"subscribe",value=>scope.workspace.to_string(),csrfToken=>laravel::session::csrf_token()?},
    )
    .into_response())
}
pub async fn public_subscribe(Params(scope): Params<Scope>, request: Request) -> laravel::Result<Response> {
    let result = newsletters::infrastructure::request_subscription(scope.workspace, request.validate().await?).await;
    feedback(&request, result, None, Notice::Accepted)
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
pub(crate) async fn confirm(Params(token): Params<Token>, request: Request) -> laravel::Result<Response> {
    let result = newsletters::public::confirm(&token.token).await;
    feedback(&request, result, None, Notice::Confirmed)
}

pub async fn send(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    request: Request,
) -> laravel::Result<Response> {
    let result = newsletters::queue_campaign(item.workspace, user.id, item.id, request.validate().await?).await;
    feedback(&request, result, Some(item.workspace), Notice::Queued)
}
