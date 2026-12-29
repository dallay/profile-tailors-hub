use super::workspaces::SELECTED;
use crate::{
    models::User,
    newsletters::{self, CampaignDetail, publications::Publication},
    workspaces::laravel_adapter,
};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    inertia::{self, props},
    prelude::*,
    routing::Params,
    session::Session,
};
use serde::Serialize;

use super::newsletters::{Item, NewsletterPages};

pub(crate) async fn content(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
) -> laravel::Result<Response> {
    let content = newsletters::campaign_content(item.workspace, user.id, item.id, pages.publication_id).await?;
    Ok(Json(content)
        .into_response()
        .with_header("cache-control", "private, no-store"))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
    session: Session,
) -> laravel::Result<Response> {
    let issue = newsletters::campaign(item.workspace, user.id, item.id, pages.publication_id).await?;
    issue_page(&user, item.workspace, &session, "NewsletterCampaign", issue, None::<()>).await
}

/// Renders a page about one issue inside its workspace shell; the review page adds its review.
pub(super) async fn issue_page(
    user: &User,
    workspace: uuid::Uuid,
    session: &Session,
    component: &'static str,
    (publications, publication, campaign): (Vec<Publication>, Publication, CampaignDetail),
    review: Option<impl Serialize>,
) -> laravel::Result<Response> {
    let spaces = laravel_adapter::list(user.id).await?;
    let active = spaces
        .iter()
        .find(|space| space.id == workspace)
        .ok_or_else(|| laravel::abort(404))?;
    session.put(SELECTED, workspace);
    Ok(inertia::render(
        component,
        props! {
            activeWorkspace => active,
            workspaces => &spaces,
            publications => publications,
            activePublication => publication,
            campaign => campaign,
            review => review,
            csrfToken => laravel::session::csrf_token()?,
        },
    )
    .into_response())
}
