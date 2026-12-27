use super::newsletter_campaigns::issue_page;
use crate::{models::User, newsletters};
use laravel::{auth::Authenticated, http::Response, prelude::*, routing::Params, session::Session};

use super::newsletters::{Item, NewsletterPages};

/// The server's review of a draft before it is sent; members see it, only owners get the
/// sealed review that sending needs.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
    session: Session,
) -> laravel::Result<Response> {
    let (publications, publication, campaign, review) =
        newsletters::campaign_review(item.workspace, user.id, item.id, pages.publication_id).await?;
    issue_page(
        &user,
        item.workspace,
        &session,
        "NewsletterCampaignReview",
        (publications, publication, campaign),
        Some(review),
    )
    .await
}
