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

fn no_cors_app() -> Application {
    app::testing::configure().with_env("CORS_ALLOWED_ORIGINS", "").create()
}

#[laravel::test(app = no_cors_app)]
async fn the_api_does_not_share_answers_with_unlisted_origins(app: Application) -> laravel::Result<()> {
    app.get("/api/version")
        .header("Origin", "https://profiletailors.com")
        .await
        .assert_ok()
        .assert_header_missing("access-control-allow-origin");
    app.get("/api/version")
        .header("Origin", "https://attacker.test")
        .await
        .assert_ok()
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
