use laravel::testing::prelude::*;

const TOKEN: &str = "test-metrics-token-12345678901234567890";
fn configured() -> Application {
    app::testing::configure()
        .with_envs([("METRICS_BEARER_TOKEN", TOKEN)])
        .create()
}
fn disabled() -> Application {
    app::testing::configure()
        .with_envs([("METRICS_BEARER_TOKEN", "")])
        .create()
}
#[laravel::test(app = disabled)]
async fn metrics_are_disabled_without_a_secret(app: Application) {
    app.get("/api/internal/metrics").await.assert_status(404);
}
#[laravel::test(app = configured)]
async fn metrics_require_the_dedicated_token_and_return_aggregates(app: Application) -> laravel::Result<()> {
    app.get("/api/internal/metrics").await.assert_status(401);
    app.get("/api/internal/metrics")
        .header("authorization", "Bearer wrong")
        .await
        .assert_status(401);
    let response = app
        .get("/api/internal/metrics")
        .header("authorization", format!("Bearer {TOKEN}"))
        .await;
    response
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_header_contains("content-type", "text/plain");
    let body = response.text();
    assert!(body.contains("profile_tailors_newsletter_deliveries{state=\"uncertain\"} 0"));
    assert!(body.contains("profile_tailors_newsletter_dispatch_last_success_timestamp_seconds 0"));
    assert!(!body.contains(TOKEN));
    assert!(!body.contains("@"));
    Ok(())
}
