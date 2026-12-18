use laravel::prelude::*;
use serde_json::json;

pub mod urls {
    use laravel::prelude::*;

    pub fn resend_webhook() -> laravel::Result<String> {
        route!(crate::newsletters::infrastructure::resend_webhook::receive)
    }
}

pub fn routes(route: &mut Router) {
    route
        .post(
            "/waitlists/profile-tailors-launch/entries",
            crate::http::handlers::platform::signup,
        )
        .middleware(laravel::http::middleware::Throttle::per_minute(5).bucket("waitlist"));
    route
        .post(
            "/webhooks/resend",
            crate::newsletters::infrastructure::resend_webhook::receive,
        )
        .middleware(laravel::http::middleware::LimitBody::bytes(65536));
    route.get("/internal/metrics", crate::http::handlers::operations::show);
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
}
