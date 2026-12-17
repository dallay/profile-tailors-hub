use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route
        .post(
            "/waitlists/profile-tailors-launch/entries",
            crate::http::handlers::platform::signup,
        )
        .middleware(laravel::http::middleware::Throttle::per_minute(5).bucket("waitlist"));
    route.post(
        "/webhooks/resend",
        crate::newsletters::infrastructure::resend_webhook::receive,
    );
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
}
