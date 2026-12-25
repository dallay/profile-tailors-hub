use laravel::http::middleware::Throttle;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};

use crate::newsletters::unsubscribe;

/// Limits unsubscribe posts per reader. Mail providers send one-click requests for many readers
/// from a few shared addresses, so a valid link is counted on its own; a link that cannot be
/// opened, or whose reader is not found, is counted against the caller's address, which limits
/// guessing. The ids sealed in a link are counted before the reader is looked up, so one link
/// cannot cause unlimited database reads.
#[middleware]
pub async fn throttle_unsubscribe(request: Request, next: Next) -> laravel::Result<Response> {
    let throttle = Throttle::per_minute(20).bucket("newsletter-unsubscribe");
    let token = decoded(request.path().rsplit('/').next().unwrap_or_default());
    let Some(sealed) = unsubscribe::sealed_ids(&token) else {
        return throttle.handle(request, next).await;
    };
    rate_limit::attempt(
        &format!("newsletter-unsubscribe-lookup:{sealed}"),
        Limit::per_minute(20),
    )
    .await??;
    match unsubscribe::link_owner(&token).await? {
        Some(owner) => throttle.by(format!("link:{owner}")).handle(request, next).await,
        None => throttle.handle(request, next).await,
    }
}

/// The path segment as the route hands it to the handler, with percent escapes decoded, so an
/// encoded link is counted the same way as a plain one. Sealed tokens are URL-safe base64, which
/// has no `+`, `&` or `=` for form decoding to treat specially.
fn decoded(segment: &str) -> String {
    url::form_urlencoded::parse(segment.as_bytes())
        .next()
        .map(|(token, _)| token.into_owned())
        .unwrap_or_default()
}
