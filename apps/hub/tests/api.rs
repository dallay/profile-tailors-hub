use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

fn cors_app() -> Application {
    app::testing::configure()
        .with_env("CORS_ALLOWED_ORIGINS", "https://profiletailors.com")
        .create()
}

#[laravel::test]
async fn the_api_only_answers_the_origins_the_allowlist_names(app: Application) -> laravel::Result<()> {
    app.get("/api/version")
        .header("Origin", "https://profiletailors.com")
        .await
        .assert_header_missing("access-control-allow-origin");
    app.get("/api/version")
        .header("Origin", "https://attacker.test")
        .await
        .assert_header_missing("access-control-allow-origin");
    Ok(())
}

#[laravel::test(app = cors_app)]
async fn the_api_answers_a_listed_origin(app: Application) -> laravel::Result<()> {
    app.get("/api/version")
        .header("Origin", "https://profiletailors.com")
        .await
        .assert_ok()
        .assert_header("access-control-allow-origin", "https://profiletailors.com");
    app.get("/api/version")
        .header("Origin", "https://attacker.test")
        .await
        .assert_ok()
        .assert_header_missing("access-control-allow-origin");
    Ok(())
}
