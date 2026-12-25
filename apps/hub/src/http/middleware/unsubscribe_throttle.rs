use laravel::http::middleware::Throttle;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

/// Limits unsubscribe posts per reader. Mail providers send one-click requests for many readers
/// from a few shared addresses, so a valid link is counted on its own; a link that cannot be
/// opened, or whose reader is not found, is counted against the caller's address, which limits
/// guessing.
#[middleware]
pub async fn throttle_unsubscribe(request: Request, next: Next) -> laravel::Result<Response> {
    let throttle = Throttle::per_minute(20).bucket("newsletter-unsubscribe");
    let token = request.path().rsplit('/').next().unwrap_or_default();
    match crate::newsletters::unsubscribe::link_owner(token).await? {
        Some(owner) => throttle.by(format!("link:{owner}")).handle(request, next).await,
        None => throttle.handle(request, next).await,
    }
}
