use app::models::User;
use laravel::auth::social::{self, Provider};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn member(verified: bool) -> laravel::Result<User> {
    let mut user = create!(User {
        name: "Member",
        email: "member@example.com",
        password: "test-passphrase-good",
    })
    .await?;
    if verified {
        laravel::model::update!(user {
            email_verified_at: laravel::now()
        })
        .await?;
    }
    Ok(user)
}

#[laravel::test]
async fn an_existing_verified_member_signs_in_with_google(app: Application) -> laravel::Result<()> {
    member(true).await?;
    let social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").verified_email("Member@Example.com"),
    );

    app.get("/auth/google/redirect").await.assert_redirect();
    social.assert_redirected(Provider::GOOGLE);

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/")
        .assert_authenticated();
    Ok(())
}

#[laravel::test]
async fn linkedin_signs_in_through_the_registered_driver(app: Application) -> laravel::Result<()> {
    member(true).await?;
    let _social = social::fake().with(
        "linkedin",
        social::User::fake("li-1").verified_email("member@example.com"),
    );

    app.get("/auth/linkedin/callback")
        .await
        .assert_redirect_to("/")
        .assert_authenticated();
    Ok(())
}

#[laravel::test]
async fn an_unknown_email_is_not_given_an_account(app: Application) -> laravel::Result<()> {
    let _social = social::fake().with(
        Provider::GITHUB,
        social::User::fake("gh-9").verified_email("stranger@example.com"),
    );

    app.get("/auth/github/callback")
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    assert_eq!(User::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn an_unverified_provider_email_does_not_sign_in(app: Application) -> laravel::Result<()> {
    member(true).await?;
    let _social = social::fake().with(
        Provider::MICROSOFT,
        social::User::fake("ms-1").unverified_email("member@example.com"),
    );

    app.get("/auth/microsoft/callback")
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn an_account_that_never_verified_its_email_is_not_linked(app: Application) -> laravel::Result<()> {
    member(false).await?;
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").verified_email("member@example.com"),
    );

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn cancelling_at_the_provider_returns_to_login(app: Application) {
    let _social = social::fake().denied(Provider::GOOGLE);

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/login")
        .assert_guest();
}

/// Google with no credentials, whatever the local `.env` says.
fn without_google() -> Application {
    app::testing::configure()
        .with_env("GOOGLE_CLIENT_ID", "")
        .with_env("GOOGLE_CLIENT_SECRET", "")
        .create()
}

#[laravel::test(app = without_google)]
async fn an_unconfigured_provider_is_not_found(app: Application) {
    app.get("/auth/google/redirect").await.assert_not_found();
}
