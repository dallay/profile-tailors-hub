mod feature_gate;
mod handle_inertia_requests;
mod response_headers;
mod unsubscribe_throttle;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use feature_gate::require_feature;
pub use handle_inertia_requests::HandleInertiaRequests;
pub use response_headers::security_headers;
pub use unsubscribe_throttle::throttle_unsubscribe;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}

/// Never generate or consume account links at an unexpected or insecure production origin.
/// The framework establishes the request origin only from an explicitly trusted proxy.
#[middleware]
pub async fn account_link_origin(request: Request, next: Next) -> laravel::Result<Response> {
    let app = &laravel::config().app;
    if (app.env == laravel::config::app::Environment::Production || app.url.starts_with("https://"))
        && (!request.is_secure() || request.origin() != app.url)
    {
        return Err(laravel::abort(503));
    }
    Ok(next.run(request).await)
}
