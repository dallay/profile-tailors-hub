use hmac::{Hmac, KeyInit, Mac};
use laravel::http::{IntoResponse, Request, Response};
use laravel::prelude::ErrorContext;
use sha2::Sha256;

use crate::{
    config::services::Metrics,
    newsletters::{
        infrastructure::operations::PostgresOperations,
        operations::{DeliveryHealth, OperationsReader},
    },
};

fn authorized(configured: &str, header: Option<&str>) -> bool {
    if configured.len() < 32 {
        return false;
    }
    let Some(token) = header.and_then(|value| value.strip_prefix("Bearer ")) else {
        return false;
    };
    let Ok(mut expected) = Hmac::<Sha256>::new_from_slice(configured.as_bytes()) else {
        return false;
    };
    expected.update(b"profile-tailors-metrics");
    let digest = expected.finalize().into_bytes();
    let Ok(mut actual) = Hmac::<Sha256>::new_from_slice(token.as_bytes()) else {
        return false;
    };
    actual.update(b"profile-tailors-metrics");
    actual.verify_slice(&digest).is_ok()
}

fn metrics(h: DeliveryHealth) -> String {
    format!(
        concat!(
            "# TYPE profile_tailors_newsletter_deliveries gauge\n",
            "profile_tailors_newsletter_deliveries{{state=\"pending\"}} {}\n",
            "profile_tailors_newsletter_deliveries{{state=\"sending\"}} {}\n",
            "profile_tailors_newsletter_deliveries{{state=\"uncertain\"}} {}\n",
            "profile_tailors_newsletter_deliveries{{state=\"failed\"}} {}\n",
            "profile_tailors_newsletter_deliveries{{state=\"suppressed\"}} {}\n",
            "# TYPE profile_tailors_newsletter_stale_sending gauge\nprofile_tailors_newsletter_stale_sending {}\n",
            "# TYPE profile_tailors_newsletter_ambiguous gauge\nprofile_tailors_newsletter_ambiguous {}\n",
            "# TYPE profile_tailors_newsletter_dispatch_last_success_timestamp_seconds gauge\nprofile_tailors_newsletter_dispatch_last_success_timestamp_seconds {}\n",
            "# TYPE profile_tailors_newsletter_dispatch_last_failure_timestamp_seconds gauge\nprofile_tailors_newsletter_dispatch_last_failure_timestamp_seconds {}\n",
        ),
        h.pending,
        h.sending,
        h.uncertain,
        h.failed,
        h.suppressed,
        h.stale_sending,
        h.ambiguous,
        h.last_succeeded_at.unwrap_or(0),
        h.last_failed_at.unwrap_or(0)
    )
}

pub(crate) async fn show(request: Request) -> laravel::Result<Response> {
    let settings = laravel::config();
    let key = settings
        .section::<Metrics>()
        .token
        .as_deref()
        .filter(|key| key.len() >= 32)
        .ok_or_else(|| laravel::abort(404))?;
    if !authorized(key, request.header("authorization")) {
        return Err(laravel::abort(401));
    }
    let health = PostgresOperations
        .delivery_health(laravel::now().timestamp().as_second())
        .await
        .context("reading newsletter delivery health for metrics endpoint")?;
    Ok(metrics(health)
        .into_response()
        .with_header("content-type", "text/plain; version=0.0.4; charset=utf-8")
        .with_header("cache-control", "no-store"))
}
