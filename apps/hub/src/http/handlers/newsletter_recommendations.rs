use super::newsletters::{self as newsletter_handlers, Item, NewsletterPages, Scope};
use crate::models::User;
use crate::newsletters::{self as newsletter_domain, recommendations::NewRecommendation};
use laravel::{auth::Authenticated, prelude::*, routing::Params};

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(pages): Query<NewsletterPages>,
    request: Request,
) -> laravel::Result<Response> {
    let input: NewRecommendation = request.validate().await?;
    let result = newsletter_domain::recommendations::create(scope.workspace, user.id, pages.publication_id, input)
        .await
        .map(|_| ());
    newsletter_handlers::feedback(
        &request,
        result,
        Some(scope.workspace),
        Some(pages),
        "recommendation_saved",
    )
}

pub(crate) async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Query(pages): Query<NewsletterPages>,
    request: Request,
) -> laravel::Result<Response> {
    let result =
        newsletter_domain::recommendations::delete(item.workspace, user.id, pages.publication_id, item.id).await;
    newsletter_handlers::feedback(
        &request,
        result,
        Some(item.workspace),
        Some(pages),
        "recommendation_deleted",
    )
}
