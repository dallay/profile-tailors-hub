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

#[derive(Deserialize)]
pub struct Scope {
    pub(super) workspace: uuid::Uuid,
}
#[derive(Deserialize)]
pub struct Item {
    pub(super) workspace: uuid::Uuid,
    pub(super) id: uuid::Uuid,
}
#[laravel::query]
#[derive(Default)]
pub struct NewsletterPages {
    #[serde(rename = "publicationId")]
    pub(super) publication_id: Option<uuid::Uuid>,
    #[serde(rename = "segmentId")]
    pub(super) segment_id: Option<uuid::Uuid>,
    #[serde(rename = "sequenceId")]
    pub(super) sequence_id: Option<uuid::Uuid>,
    #[serde(rename = "ref")]
    pub(super) referral_code: Option<String>,
    pub(super) subscribers_page: Option<u64>,
    pub(super) campaigns_page: Option<u64>,
    pub(super) tab: Option<String>,
}

pub async fn index(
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
    let (
        publications,
        active_publication,
        active_segment,
        subscribers,
        campaigns,
        templates,
        segments,
        sequences,
        active_sequence,
        sequence_steps,
        sequence_runs,
        recommendations,
        resend_account,
        analytics,
        deliverability,
        domains,
        sender,
        subscriber_imports,
    ) = newsletters::list(newsletters::ListInput {
        workspace: scope.workspace,
        user: user.id,
        publication_id: pages.publication_id,
        segment_id: pages.segment_id,
        sequence_id: pages.sequence_id,
        tab: pages.tab.as_deref().unwrap_or("overview"),
        subscribers_page: pages.subscribers_page.unwrap_or(1),
        campaigns_page: pages.campaigns_page.unwrap_or(1),
    })
    .await?;
    session.put(SELECTED, scope.workspace);
    Ok(inertia::render(
        "Newsletters",
        props! {
            activeWorkspace => active,
            workspaces => &spaces,
            publications => publications,
            activePublication => active_publication,
            activeSegment => active_segment,
            activeSegmentId => pages.segment_id,
            templates => templates,
            segments => segments,
            sequences => sequences,
            activeSequence => active_sequence,
            sequenceSteps => sequence_steps,
            sequenceRuns => sequence_runs,
            resendAccount => resend_account,
            analytics => analytics,
            deliverability => deliverability,
            domains => domains,
            sender => sender,
            activeSequenceId => pages.sequence_id,
            recommendations => recommendations,
            csrfToken => laravel::session::csrf_token()?,
            mailDriver => laravel::config().mail.default.clone(),
            subscribers => subscribers,
            subscriberImports => subscriber_imports,
            campaigns => campaigns,
        },
    )
    .into_response())
}

#[derive(Serialize)]
struct NewsletterFeedback {
    kind: &'static str,
    code: &'static str,
}

pub(super) fn feedback(
    request: &Request,
    result: laravel::Result<()>,
    workspace: Option<uuid::Uuid>,
    pages: Option<NewsletterPages>,
    code: &'static str,
) -> laravel::Result<Response> {
    if let Err(error) = result {
        // A field-specific error already says what to fix, so it is kept as it is.
        if request.header("x-inertia").is_none() || error.is::<laravel::validation::InvalidInput>() {
            return Err(error);
        }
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
    inertia::flash("newsletter", NewsletterFeedback { kind: "success", code })?;
    let target = match workspace {
        Some(id) => {
            let pages = pages.unwrap_or_default();
            newsletters::list_url(
                id,
                pages.publication_id,
                pages.segment_id,
                pages.subscribers_page.unwrap_or(1),
                pages.campaigns_page.unwrap_or(1),
                pages.tab.as_deref().unwrap_or("issues"),
            )
        }
        None => request.path().to_owned(),
    };
    Ok(Redirect::to(target).into_response())
}

fn public_feedback(request: &Request, result: laravel::Result<()>, target: String) -> laravel::Result<Response> {
    if let Err(error) = result {
        if request.header("x-inertia").is_none() {
            return Err(error);
        }
        let message = match error.status().as_u16() {
            404 => "This link is invalid or has expired.",
            409 => "This address has already subscribed.",
            422 => "Enter a valid email address and consent to subscribe.",
            _ => return Err(error),
        };
        return Err(laravel::validation::InvalidInput::new()
            .with("newsletter", message)
            .into());
    }
    inertia::flash(
        "newsletter",
        NewsletterFeedback {
            kind: "success",
            code: "subscription_requested",
        },
    )?;
    Ok(Redirect::to(target).into_response())
}

pub async fn subscribe(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(pages): Query<NewsletterPages>,
    request: Request,
) -> laravel::Result<Response> {
    let result = newsletters::subscribe(
        scope.workspace,
        user.id,
        pages.publication_id,
        request.validate().await?,
    )
    .await;
    feedback(&request, result, Some(scope.workspace), Some(pages), "subscriber_added")
}
pub(crate) async fn suppress(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
    request: Request,
) -> laravel::Result<Response> {
    let result = newsletters::suppress(item.workspace, user.id, pages.publication_id, item.id).await;
    feedback(
        &request,
        result,
        Some(item.workspace),
        Some(pages),
        "subscriber_unsubscribed",
    )
}
pub async fn create(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(pages): Query<NewsletterPages>,
    request: Request,
) -> laravel::Result<Response> {
    let result = newsletters::save(
        scope.workspace,
        user.id,
        pages.publication_id,
        None,
        request.validate().await?,
    )
    .await;
    feedback(&request, result, Some(scope.workspace), Some(pages), "campaign_saved")
}
pub(crate) async fn update(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
    request: Request,
) -> laravel::Result<Response> {
    let result = newsletters::save(
        item.workspace,
        user.id,
        pages.publication_id,
        Some(item.id),
        request.validate().await?,
    )
    .await;
    feedback(&request, result, Some(item.workspace), Some(pages), "campaign_saved")
}

#[derive(Deserialize)]
pub(crate) struct Token {
    token: String,
}
pub(crate) async fn unsubscribe_form(Params(token): Params<Token>) -> laravel::Result<Response> {
    let (confirmation, expired) = newsletters::unsubscribe::confirmation_link(&token.token).await?;
    Ok(inertia::render(
        "NewsletterUnsubscribe",
        props! {token=>confirmation,csrfToken=>laravel::session::csrf_token()?,expired=>expired},
    )
    .into_response()
    .with_header("referrer-policy", "no-referrer")
    .with_header("cache-control", "no-store"))
}
/// The RFC 8058 body a mail client posts when the reader presses its unsubscribe button.
#[laravel::input]
struct OneClick {
    #[serde(rename = "List-Unsubscribe")]
    list_unsubscribe: Option<String>,
}

pub(crate) async fn unsubscribe(Params(token): Params<Token>, request: Request) -> laravel::Result<Response> {
    let one_click = request
        .parse::<OneClick>()
        .is_ok_and(|body| body.list_unsubscribe.as_deref() == Some("One-Click"));
    let result = newsletters::unsubscribe::apply(&token.token, one_click).await;
    if one_click {
        let message = match result? {
            newsletters::unsubscribe::ApplyOutcome::Unsubscribed => "You have been unsubscribed.",
            newsletters::unsubscribe::ApplyOutcome::Stale => "An earlier unsubscribe request was already superseded.",
        };
        return Ok(message
            .into_response()
            .with_header("referrer-policy", "no-referrer")
            .with_header("cache-control", "no-store"));
    }
    feedback(
        &request,
        result.and_then(|outcome| match outcome {
            newsletters::unsubscribe::ApplyOutcome::Unsubscribed => Ok(()),
            newsletters::unsubscribe::ApplyOutcome::Stale => Err(laravel::abort(409)),
        }),
        None,
        None,
        "unsubscribed",
    )
}

pub(crate) async fn subscribe_form(
    Params(scope): Params<Scope>,
    Query(pages): Query<NewsletterPages>,
) -> laravel::Result<Response> {
    let publication = newsletters::public::publication(scope.workspace, pages.publication_id).await?;
    Ok(inertia::render(
        "NewsletterPublic",
        props! {
            mode=>"subscribe",
            value=>scope.workspace.to_string(),
            publicationId=>publication.as_ref().map(|publication| publication.id),
            publicationName=>publication.map(|publication| publication.name),
            referralCode=>pages.referral_code,
            csrfToken=>laravel::session::csrf_token()?
        },
    )
    .into_response())
}
pub async fn public_subscribe(
    Params(scope): Params<Scope>,
    Query(pages): Query<NewsletterPages>,
    request: Request,
) -> laravel::Result<Response> {
    let result = newsletters::infrastructure::request_subscription(
        scope.workspace,
        pages.publication_id,
        pages.referral_code,
        request.validate().await?,
    )
    .await;
    let target = match pages.publication_id {
        Some(publication) => format!("/newsletters/subscribe/{}?publicationId={publication}", scope.workspace),
        None => format!("/newsletters/subscribe/{}", scope.workspace),
    };
    public_feedback(&request, result, target)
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
    feedback(&request, result, None, None, "subscription_confirmed")
}

pub async fn send(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
    request: Request,
) -> laravel::Result<Response> {
    let result = newsletters::queue_campaign(
        item.workspace,
        user.id,
        pages.publication_id,
        item.id,
        request.validate().await?,
    )
    .await;
    feedback(&request, result, Some(item.workspace), Some(pages), "campaign_queued")
}
