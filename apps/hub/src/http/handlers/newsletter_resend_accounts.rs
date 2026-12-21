use super::newsletters::{self as newsletter_handlers, NewsletterPages, Scope};
use crate::{models::User, newsletters::providers};
use laravel::{auth::Authenticated, prelude::*, routing::Params};

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(pages): Query<NewsletterPages>,
    request: Request,
) -> laravel::Result<Response> {
    let input: providers::ResendKeyInput = request.validate().await?;
    let result = providers::store_resend_key(scope.workspace, user.id, input).await;
    newsletter_handlers::feedback(&request, result, Some(scope.workspace), Some(pages), "resend_key_saved")
}

pub(crate) async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(pages): Query<NewsletterPages>,
    request: Request,
) -> laravel::Result<Response> {
    let result = providers::delete_resend_key(scope.workspace, user.id).await;
    newsletter_handlers::feedback(
        &request,
        result,
        Some(scope.workspace),
        Some(pages),
        "resend_key_deleted",
    )
}
