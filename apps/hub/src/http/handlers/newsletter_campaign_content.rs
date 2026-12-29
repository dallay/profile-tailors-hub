use crate::{models::User, newsletters};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    prelude::*,
    routing::Params,
};

use super::newsletters::{Item, NewsletterPages};

pub(crate) async fn show(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
) -> laravel::Result<Response> {
    let content = newsletters::campaign_content(item.workspace, user.id, item.id, pages.publication_id).await?;
    Ok(Json(content)
        .into_response()
        .with_header("cache-control", "private, no-store"))
}
