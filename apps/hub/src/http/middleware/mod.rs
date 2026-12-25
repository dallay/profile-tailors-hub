mod handle_inertia_requests;
mod response_headers;
mod unsubscribe_throttle;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;
pub use response_headers::security_headers;
pub use unsubscribe_throttle::throttle_unsubscribe;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
