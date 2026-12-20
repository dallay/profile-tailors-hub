use laravel::testing::prelude::*;

fn secure_app() -> Application {
    app::testing::configure()
        .with_env("APP_URL", "https://hub.profiletailors.com")
        .create()
}

fn plain_app() -> Application {
    app::testing::configure()
        .with_env("APP_URL", "http://localhost:9890")
        .create()
}

#[laravel::test]
async fn pages_carry_the_browser_hardening_headers(app: Application) -> laravel::Result<()> {
    let response = app.get("/login").await;
    response.assert_ok();
    response.assert_header("x-frame-options", "DENY");
    response.assert_header("referrer-policy", "strict-origin-when-cross-origin");
    response.assert_header("x-content-type-options", "nosniff");
    response.assert_header_present("permissions-policy");
    response.assert_header_contains("content-security-policy", "default-src 'self'");
    response.assert_header_contains("content-security-policy", "object-src 'none'");
    response.assert_header_contains("content-security-policy", "frame-ancestors 'none'");
    Ok(())
}

#[laravel::test]
async fn the_policy_nonce_matches_the_scripts_the_page_carries(app: Application) -> laravel::Result<()> {
    let response = app.get("/login").await;
    let policy = response
        .header("content-security-policy")
        .expect("the page carries a content security policy");
    let nonce = policy
        .split("'nonce-")
        .nth(1)
        .and_then(|rest| rest.split('\'').next())
        .expect("the policy names a nonce");
    response.assert_see(&format!("nonce=\"{nonce}\""));
    Ok(())
}

#[laravel::test(app = secure_app)]
async fn secure_responses_ask_the_browser_to_pin_the_transport(app: Application) -> laravel::Result<()> {
    app.get("/login")
        .await
        .assert_ok()
        .assert_header_contains("strict-transport-security", "max-age=");
    Ok(())
}

#[laravel::test(app = plain_app)]
async fn plain_responses_leave_the_transport_alone(app: Application) -> laravel::Result<()> {
    app.get("/login")
        .await
        .assert_header_missing("strict-transport-security");
    Ok(())
}
