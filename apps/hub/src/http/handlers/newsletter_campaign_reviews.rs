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

use super::newsletters::{Item, NewsletterPages};

/// The server's review of a draft before it is sent; members see it, only owners send.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
    session: Session,
) -> laravel::Result<Response> {
    let spaces = laravel_adapter::list(user.id).await?;
    let active = spaces
        .iter()
        .find(|space| space.id == item.workspace)
        .ok_or_else(|| laravel::abort(404))?;
    let (publications, publication, campaign, review) =
        newsletters::campaign_review(item.workspace, user.id, item.id, pages.publication_id).await?;
    session.put(SELECTED, item.workspace);
    Ok(inertia::render(
        "NewsletterCampaignReview",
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
