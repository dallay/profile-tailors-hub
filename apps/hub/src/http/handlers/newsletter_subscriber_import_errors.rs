use crate::{models::User, newsletters};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Response},
    prelude::*,
    routing::Params,
};

use super::newsletters::{Item, NewsletterPages};

pub(crate) async fn show(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
) -> laravel::Result<Response> {
    let csv = newsletters::imports::errors_csv(item.workspace, user.id, pages.publication_id, item.id).await?;
    Ok(csv
        .into_response()
        .with_header("content-type", "text/csv; charset=utf-8")
        .with_header(
            "content-disposition",
            format!("attachment; filename=\"subscriber-import-errors-{}.csv\"", item.id),
        )
        .with_header("cache-control", "private, no-store")
        .with_header("x-content-type-options", "nosniff"))
}
