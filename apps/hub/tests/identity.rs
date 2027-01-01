use app::models::User;
use laravel::testing::prelude::*;
use laravel::{db, model::create};

fn public_signup() -> Application {
    app::testing::configure().with_env("REGISTRATION_OPEN", "true").create()
}

fn credentials(email: &str) -> serde_json::Value {
    json!({
        "name": "Example User",
        "email": email,
        "password": "test-passphrase-good",
        "password_confirmation": "test-passphrase-good"
    })
}

#[laravel::test]
async fn login_is_public_but_workspace_routes_require_a_session(app: Application) {
    app.get("/login").await.assert_ok();
    app.get("/workspaces").await.assert_redirect_to("/login");
    app.get("/").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_login_page_renders_the_auth_feature_page(app: Application) {
    let page = app.get("/login").await;
    page.assert_ok();
    assert!(page.text().contains(r#""component":"auth\/Login""#));
}

#[laravel::test]
async fn invite_only_default_does_not_create_an_account_from_an_uninvited_request(
    app: Application,
) -> laravel::Result<()> {
    app.post("/register")
        .json(credentials("guest@example.com"))
        .await
        .assert_status(422);
    assert_eq!(User::query().count().await?, 0);
    assert_eq!(db::table("workspaces").count().await?, 0);
    assert_eq!(db::table("outbox_events").count().await?, 0);
    Ok(())
}

#[laravel::test(app = public_signup)]
async fn registration_provisions_one_workspace_and_events_without_verifying_the_email(
    app: Application,
) -> laravel::Result<()> {
    app.post("/register")
        .json(credentials("Example@Example.com"))
        .await
        .assert_redirect_to("/verify-email")
        .assert_authenticated();
    let user = User::first_where(User::email.eq("example@example.com"))
        .await?
        .expect("normalized account was stored");
    assert!(user.email_verified_at.is_none());
    assert_eq!(db::table("workspaces").count().await?, 1);
    assert_eq!(db::table("workspace_memberships").count().await?, 1);
    assert_eq!(db::table("outbox_events").count().await?, 2);
    app.get("/workspaces")
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");
    app.post("/register")
        .json(credentials("example@example.com"))
        .await
        .assert_status(422);
    assert_eq!(User::query().count().await?, 1);
    assert_eq!(db::table("workspaces").count().await?, 1);
    assert_eq!(db::table("outbox_events").count().await?, 2);

    let connection = db::default_connection()?;
    for _ in 0..2 {
        assert!(app::outbox::dispatch_one(&connection, app::listeners::workspace_activity::apply).await?);
    }
    assert_eq!(db::table("workspace_activity").count().await?, 2);
    Ok(())
}

#[laravel::test]
async fn verified_session_can_view_workspaces_and_logout(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Verified user",
        email: "verified@example.com",
        email_verified_at: laravel::now(),
        password: "test-passphrase-good"
    })
    .await?;
    let page = app.get("/workspaces").acting_as(&user).await;
    page.assert_ok();
    assert!(page.text().contains(r#""encryptHistory":true"#));
    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn invite_signup_rolls_back_until_the_exact_recipient_redeems_it(app: Application) -> laravel::Result<()> {
    use laravel::db::col;
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Team"}))
        .await
        .assert_ok();
    let workspace_id = db::table("workspaces")
        .filter(col("name").eq("Team"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let issued = app
        .post(format!("/workspaces/{workspace_id}/invitations"))
        .acting_as(&owner)
        .json(json!({"email":"invited@example.com"}))
        .await;
    issued.assert_ok();
    let issued_json = issued.json();
    let token = issued_json["path"].as_str().unwrap().split_once("#invite=").unwrap().1;

    let mut wrong_address = credentials("other@example.com");
    wrong_address["invite_token"] = json!(token);
    app.post("/register").json(wrong_address).await.assert_status(422);
    assert_eq!(User::query().count().await?, 1);
    assert_eq!(db::table("workspaces").count().await?, 1);

    let mut invitee = credentials("Invited@example.com");
    invitee["invite_token"] = json!(token);
    app.post("/register")
        .json(invitee.clone())
        .await
        .assert_redirect_to("/verify-email");
    let user = User::first_where(User::email.eq("invited@example.com")).await?.unwrap();
    assert!(user.email_verified_at.is_none());
    assert_eq!(db::table("workspaces").count().await?, 2);
    app.assert_database_has(
        "workspace_memberships",
        json!({
            "workspace_id": workspace_id, "user_id": user.id, "role": "member"
        }),
    )
    .await;
    app.get(format!("/workspaces/{workspace_id}"))
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");
    app.post("/register").json(invitee).await.assert_status(422);
    assert_eq!(db::table("workspaces").count().await?, 2);
    Ok(())
}

#[laravel::test]
async fn bootstrap_skips_when_an_account_already_exists(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;

    app.command("identity:bootstrap")
        .await
        .assert_successful()
        .assert_error_output_contains("already exists");

    Ok(())
}

fn private_https_proxy() -> Application {
    app::testing::configure()
        .with_envs([
            ("APP_NAME", "Laravel"),
            ("APP_URL", "https://hub.example.test"),
            ("HUB_TRUSTED_PROXY_IPS", "192.0.2.10"),
        ])
        .create()
}

#[laravel::test(app = private_https_proxy)]
async fn transactional_verification_is_branded_and_works_behind_the_exact_proxy(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Example owner",
        email: "owner@example.test",
        password: "test-passphrase-good"
    })
    .await?;
    let mail = laravel::mail::fake();
    app.post("http://hub.example.test/email/verification-notification")
        .acting_as(&user)
        .with_ip([192, 0, 2, 10])
        .header("x-forwarded-proto", "https")
        .header("x-forwarded-host", "hub.example.test")
        .await
        .assert_redirect_to("/verify-email");
    let queued = mail.queued::<laravel::auth::VerificationEmail>();
    assert_eq!(queued.len(), 1);
    let text = queued[0].text().expect("plain text email");
    let html = queued[0].html().expect("HTML email");
    assert!(text.contains("Profile Tailors") && !text.contains("Laravel"));
    assert!(html.contains("Profile Tailors") && !html.contains("Laravel"));
    assert!(html.contains("#B91C1C") && html.contains("Verify email address"));
    assert!(!text.contains("http://hub.example.test/verify-email/"));
    let link = text
        .split_whitespace()
        .find(|word| word.starts_with("https://hub.example.test/verify-email/"))
        .expect("HTTPS signed link");
    let path = link.strip_prefix("https://hub.example.test").unwrap();
    app.get(format!("http://hub.example.test{path}"))
        .acting_as(&user)
        .with_ip([192, 0, 2, 10])
        .header("x-forwarded-proto", "https")
        .header("x-forwarded-host", "hub.example.test")
        .await
        .assert_redirect();
    let verified = User::first_where(User::email.eq("owner@example.test")).await?.unwrap();
    assert!(verified.email_verified_at.is_some());
    Ok(())
}

#[laravel::test(app = private_https_proxy)]
async fn untrusted_proxy_headers_cannot_queue_account_links(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Example owner",
        email: "owner@example.test",
        password: "test-passphrase-good"
    })
    .await?;
    let mail = laravel::mail::fake();
    app.post("http://hub.example.test/email/verification-notification")
        .acting_as(&user)
        .with_ip([192, 0, 2, 11])
        .header("x-forwarded-proto", "https")
        .header("x-forwarded-host", "hub.example.test")
        .await
        .assert_status(503);
    app.post("http://hub.example.test/forgot-password")
        .with_ip([192, 0, 2, 11])
        .header("x-forwarded-proto", "https")
        .header("x-forwarded-host", "hub.example.test")
        .json(json!({"email": "owner@example.test"}))
        .await
        .assert_status(503);
    mail.assert_queued_times::<laravel::auth::VerificationEmail>(0);
    mail.assert_queued_times::<laravel::auth::ResetPasswordEmail>(0);
    Ok(())
}

#[laravel::test(app = private_https_proxy)]
async fn password_reset_uses_the_same_branded_https_template(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Example owner",
        email: "owner@example.test",
        password: "test-passphrase-good"
    })
    .await?;
    let mail = laravel::mail::fake();
    app.post("http://hub.example.test/forgot-password")
        .with_ip([192, 0, 2, 10])
        .header("x-forwarded-proto", "https")
        .header("x-forwarded-host", "hub.example.test")
        .json(json!({"email": "owner@example.test"}))
        .await
        .assert_redirect_to("/forgot-password");
    let queued = mail.queued::<laravel::auth::ResetPasswordEmail>();
    assert_eq!(queued.len(), 1);
    let text = queued[0].text().expect("plain text reset email");
    let html = queued[0].html().expect("HTML reset email");
    assert!(text.contains("Profile Tailors") && !text.contains("Laravel"));
    assert!(
        html.contains("Profile Tailors")
            && !html.contains("Laravel")
            && html.contains("#B91C1C")
            && html.contains("Reset password")
    );
    assert!(text.contains("https://hub.example.test/reset-password/"));
    assert!(!text.contains("http://hub.example.test/reset-password/"));
    Ok(())
}
