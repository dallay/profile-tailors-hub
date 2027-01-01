use app::{models::User, routes::web::urls};
use laravel::{
    db::{self, col},
    testing::prelude::*,
};

#[laravel::test]
async fn newsletter_recommendations_are_publication_scoped_and_require_https(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Newsletter recommendations"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Newsletter recommendations"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("newsletter workspace");
    app.get(format!("/w/{workspace}/newsletters"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Newsletters");
    let publication = db::table("newsletter_publications")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("main publication");
    app.post(format!("/w/{workspace}/newsletters/publications"))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([("name", "Other publication")])
        .await
        .assert_redirect();
    let other_publication = db::table("newsletter_publications")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("name").eq("Other publication"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("other publication");

    app.post(format!(
        "/w/{workspace}/newsletters/recommendations?publicationId={publication}"
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([
        ("name", "The Example Letter"),
        ("url", "https://example.test/newsletter"),
        ("description", "A related publication"),
    ])
    .await
    .assert_redirect();
    app.get(format!("/newsletters/publications/{publication}"))
        .await
        .assert_inertia()
        .component("NewsletterArchive")
        .has_count("recommendations", 1)
        .equals("recommendations.0.name", "The Example Letter");
    app.get(format!("/newsletters/publications/{other_publication}"))
        .await
        .assert_inertia()
        .has_count("recommendations", 0);
    app.post(format!(
        "/w/{workspace}/newsletters/recommendations?publicationId={publication}"
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([
        ("name", "Insecure link"),
        ("url", "http://example.test"),
        ("description", "Must not be shown"),
    ])
    .await
    .assert_redirect();
    app.get(format!("/newsletters/publications/{publication}"))
        .await
        .assert_inertia()
        .has_count("recommendations", 1);
    Ok(())
}

#[laravel::test]
async fn newsletter_referrals_count_only_subscribers_who_confirm_their_address(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Newsletter referrals"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Newsletter referrals"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("newsletter workspace");
    app.get(format!("/w/{workspace}/newsletters"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Newsletters");
    let publication: uuid::Uuid = db::table("newsletter_publications")
        .filter(col("workspace_id").eq(workspace))
        .value("id")
        .await?
        .expect("main publication");
    app.post(format!(
        "/w/{workspace}/newsletters/subscribers?publicationId={publication}"
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([
        ("email", "referrer@example.test"),
        ("consent_source", "Confirmed newsletter request"),
        ("confirmed", "true"),
    ])
    .await
    .assert_redirect();
    let referrer = db::table("newsletter_subscribers")
        .filter(col("publication_id").eq(publication))
        .filter(col("email").eq("referrer@example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("referral source");
    let referral_code = db::table("newsletter_subscribers")
        .filter(col("id").eq(referrer))
        .value::<String>("referral_code")
        .await?
        .expect("referral code");
    let mail = laravel::mail::fake();
    let signup = format!("/newsletters/subscribe/{workspace}?publicationId={publication}&ref={referral_code}");
    app.post(&signup)
        .form([("email", "referred@example.test"), ("consent", "true")])
        .await
        .assert_redirect();
    let referred = db::table("newsletter_subscribers")
        .filter(col("publication_id").eq(publication))
        .filter(col("email").eq("referred@example.test"));
    let referred_id = referred
        .clone()
        .value::<uuid::Uuid>("id")
        .await?
        .expect("referred subscriber");
    assert_eq!(
        referred.clone().value::<String>("status").await?.as_deref(),
        Some("pending")
    );
    assert_eq!(referred.value::<uuid::Uuid>("referred_by").await?, Some(referrer));
    app.get(format!(
        "/w/{workspace}/newsletters?publicationId={publication}&tab=referrals"
    ))
    .acting_as(&owner)
    .await
    .assert_inertia()
    .equals("subscribers.data.0.referral_count", 0);

    let captured = std::sync::Mutex::new(String::new());
    mail.assert_sent_where::<laravel::mail::Message>(|queued| {
        let token = queued
            .text()
            .and_then(|text| text.split("/newsletters/confirm/").nth(1))
            .and_then(|part| part.split_whitespace().next());
        if let Some(token) = token {
            *captured.lock().unwrap() = token.to_owned();
            true
        } else {
            false
        }
    });
    let token = captured.into_inner().unwrap();
    app.post(urls::newsletter_confirm(&token)?).await.assert_redirect();
    app.get(format!(
        "/w/{workspace}/newsletters?publicationId={publication}&tab=referrals"
    ))
    .acting_as(&owner)
    .await
    .assert_inertia()
    .equals("subscribers.data.1.referral_count", 1)
    .equals("subscribers.data.1.email", "referrer@example.test")
    .equals("subscribers.data.1.id", referrer);
    app.assert_database_has(
        "newsletter_subscribers",
        json!({"id":referred_id,"status":"subscribed"}),
    )
    .await;
    Ok(())
}

fn transactional_only_app() -> Application {
    app::testing::configure()
        .with_env("NEWSLETTER_DELIVERY_ENABLED", "false")
        .with_env("MAIL_MAILER", "resend")
        .with_env("RESEND_API_KEY", "synthetic-test-key")
        .create()
}

#[laravel::test(app = transactional_only_app)]
async fn transactional_mail_remains_available_when_newsletter_delivery_is_disabled(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Transactional-only pilot"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Transactional-only pilot"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("pilot workspace");
    app.get(format!("/w/{workspace}/newsletters"))
        .acting_as(&owner)
        .await
        .assert_ok();
    let publication = db::table("newsletter_publications")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("pilot publication");
    let mail = laravel::mail::fake();
    app.post(format!(
        "/newsletters/subscribe/{workspace}?publicationId={publication}"
    ))
    .form([("email", "subscriber@example.test"), ("consent", "true")])
    .await
    .assert_status(503);
    assert_eq!(
        db::table("newsletter_subscribers")
            .filter(col("publication_id").eq(publication))
            .count()
            .await?,
        0
    );
    mail.assert_nothing_sent();
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns?publicationId={publication}"
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([("subject", "Private pilot draft"), ("body", "Draft content")])
    .await
    .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("publication_id").eq(publication))
        .filter(col("subject").eq("Private pilot draft"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("pilot draft");
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns/{campaign}/send?publicationId={publication}"
    ))
    .acting_as(&owner)
    .json(json!({"revision": 1, "review": "not-used-while-disabled", "acknowledged": true}))
    .await
    .assert_status(503);
    app.assert_database_has("newsletter_campaigns", json!({"id": campaign, "state": "draft"}))
        .await;
    // Existing queued material must also remain untouched while the transport is disabled.
    db::default_connection()?
        .transaction(async move |tx| {
            tx.query("UPDATE newsletter_campaigns SET state='queued' WHERE id=$1")
                .bind(campaign)
                .statement()
                .await?;
            Ok(())
        })
        .await?;
    app::newsletters::infrastructure::dispatch_monitored().await?;
    assert!(!app::newsletters::infrastructure::deliver_one().await?);
    app::newsletters::infrastructure::reconcile().await?;
    app.assert_database_has("newsletter_campaigns", json!({"id": campaign, "state": "queued"}))
        .await;
    mail.assert_nothing_sent();
    mail.assert_queued_times::<laravel::mail::Message>(0);

    let unverified = laravel::model::create!(User {
        name: "Pilot account",
        email: "account@example.test",
        password: "test-passphrase-good",
    })
    .await?;
    app.post("/email/verification-notification")
        .acting_as(&unverified)
        .await
        .assert_redirect_to("/verify-email");
    mail.assert_queued_to::<laravel::auth::VerificationEmail>("account@example.test");
    mail.assert_queued_times::<laravel::auth::VerificationEmail>(1);
    Ok(())
}
