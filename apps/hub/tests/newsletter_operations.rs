use app::models::User;
use laravel::{
    db::{self, col},
    testing::prelude::*,
};

mod newsletter_support;

#[laravel::test]
async fn newsletter_workspace_resend_key_is_encrypted_and_not_returned_to_the_page(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Newsletter sending settings"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Newsletter sending settings"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("newsletter workspace");
    app.get(format!("/w/{workspace}/newsletters"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Newsletters");

    let api_key = "re_workspace_private_key";
    app.post(format!("/w/{workspace}/newsletters/providers/resend"))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([("api_key", api_key)])
        .await
        .assert_redirect();
    let encrypted = db::table("newsletter_provider_accounts")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("provider").eq("resend"))
        .value::<String>("encrypted_key")
        .await?
        .expect("encrypted provider key");
    assert_ne!(encrypted, api_key);
    assert_eq!(laravel::crypt::decrypt_string(&encrypted)?, api_key);

    app.get(format!("/w/{workspace}/newsletters?tab=sending"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Newsletters")
        .equals("resendAccount.configured", true)
        .equals("resendAccount.keyLastFour", "_key");
    Ok(())
}

#[laravel::test]
async fn newsletter_analytics_reports_only_real_delivery_outcomes(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Newsletter delivery analytics"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Newsletter delivery analytics"))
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

    for index in 0..5 {
        app.post(format!(
            "/w/{workspace}/newsletters/subscribers?publicationId={publication}"
        ))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([
            ("email", format!("analytics-{index}@example.test")),
            ("consent_source", "Analytics test".to_owned()),
            ("confirmed", "true".to_owned()),
        ])
        .await
        .assert_redirect();
    }
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns?publicationId={publication}"
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([("subject", "Analytics issue"), ("body", "Issue content")])
    .await
    .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("publication_id").eq(publication))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("newsletter campaign");
    let mut subscribers = Vec::new();
    for index in 0..5 {
        let email = format!("analytics-{index}@example.test");
        let subscriber = db::table("newsletter_subscribers")
            .filter(col("publication_id").eq(publication))
            .filter(col("email").eq(email))
            .value::<uuid::Uuid>("id")
            .await?
            .expect("analytics subscriber");
        subscribers.push(subscriber);
    }
    db::transaction(async move |tx| {
        for (subscriber, (state, outcome)) in subscribers.into_iter().zip([
            ("sent", Some("delivered")),
            ("failed", Some("bounced")),
            ("uncertain", None),
            ("suppressed", Some("complained")),
            ("pending", None),
        ]) {
            tx.query("INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,state,provider_outcome,publication_id) SELECT $1,$2,$3,$4,publication_id FROM newsletter_campaigns WHERE id=$1")
                .bind(campaign)
                .bind(subscriber)
                .bind(state)
                .bind(outcome)
                .statement()
                .await?;
        }
        Ok(())
    })
    .await?;
    app.get(format!(
        "/w/{workspace}/newsletters?publicationId={publication}&tab=analytics"
    ))
    .acting_as(&owner)
    .await
    .assert_inertia()
    .component("Newsletters")
    .equals("analytics.sent", 1)
    .equals("analytics.failed", 1)
    .equals("analytics.uncertain", 1)
    .equals("analytics.suppressed", 1)
    .equals("analytics.pending", 1)
    .equals("deliverability.bounced", 1)
    .equals("deliverability.complained", 1);
    Ok(())
}

fn secure_app() -> Application {
    app::testing::configure()
        .with_env("APP_URL", "https://hub.example.test")
        .create()
}

#[laravel::test(app = secure_app)]
async fn workspace_resend_key_verifies_domain_and_sends_with_publication_sender(
    app: Application,
) -> laravel::Result<()> {
    use laravel::http::client;

    let domain_record = json!({
        "record":"TXT",
        "name":"_resend.news.example.test",
        "type":"TXT",
        "value":"resend-verification=token",
        "status":"verified",
        "ttl":"Auto"
    });
    let verified_domain = json!({
        "id":"domain_workspace_news",
        "name":"news.example.test",
        "status":"verified",
        "region":"us-east-1",
        "records":[domain_record]
    });
    let http = client::fake()
        .with(
            "api.resend.com/domains/*",
            client::sequence()
                .push(json!({"object":"domain","id":"domain_workspace_news"}))
                .push(verified_domain.clone())
                .when_empty(verified_domain),
        )
        .with(
            "api.resend.com/domains",
            json!({
                "id":"domain_workspace_news",
                "name":"news.example.test",
                "status":"not_started",
                "region":"us-east-1",
                "records":[domain_record]
            }),
        )
        .with("api.resend.com/emails", json!({"id":"email_workspace_delivery"}))
        .prevent_stray_requests();
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Workspace Resend sender"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Workspace Resend sender"))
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

    app.post(format!("/w/{workspace}/newsletters/providers/resend"))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([("api_key", "re_workspace_private_key")])
        .await
        .assert_redirect();
    app.post(format!(
        "/w/{workspace}/newsletters/domains?publicationId={publication}"
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([("name", "news.example.test"), ("region", "us-east-1")])
    .await
    .assert_redirect();
    let domain = db::table("newsletter_domains")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("workspace domain");
    app.post(format!(
        "/w/{workspace}/newsletters/domains/{domain}/verify?publicationId={publication}"
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .await
    .assert_redirect();
    assert_eq!(
        db::table("newsletter_domains")
            .filter(col("id").eq(domain))
            .value::<String>("status")
            .await?
            .as_deref(),
        Some("verified"),
    );
    app.post(format!(
        "/w/{workspace}/newsletters/publications/{publication}/sender?publicationId={publication}"
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([
        ("use_global", "false"),
        ("from_name", "Workspace Newsletter"),
        ("from_email", "dispatch@news.example.test"),
        ("domain_id", &domain.to_string()),
    ])
    .await
    .assert_redirect();
    app.post(format!(
        "/w/{workspace}/newsletters/subscribers?publicationId={publication}"
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([
        ("email", "byok-reader@example.test"),
        ("consent_source", "Confirmed signup"),
        ("confirmed", "true"),
    ])
    .await
    .assert_redirect();
    let subscriber = db::table("newsletter_subscribers")
        .filter(col("publication_id").eq(publication))
        .filter(col("email").eq("byok-reader@example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("byok subscriber");
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns?publicationId={publication}"
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([("subject", "BYOK issue"), ("body", "Issue content")])
    .await
    .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("publication_id").eq(publication))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("newsletter campaign");
    let revision = db::table("newsletter_campaigns")
        .filter(col("id").eq(campaign))
        .value::<i64>("revision")
        .await?
        .expect("campaign revision")
        .to_string();
    let review = newsletter_support::review_token(&app, &owner, workspace, campaign)
        .await
        .expect("an owner gets a review token");
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns/{campaign}/send?publicationId={publication}"
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([
        ("revision", revision.as_str()),
        ("review", review.as_str()),
        ("acknowledged", "true"),
    ])
    .await
    .assert_redirect();

    assert!(app::newsletters::infrastructure::deliver_one().await?);
    assert_eq!(
        db::table("newsletter_deliveries")
            .filter(col("campaign_id").eq(campaign))
            .value::<String>("state")
            .await?
            .as_deref(),
        Some("sent"),
    );
    http.assert_sent_count(4);
    http.assert_sent(|request| {
        request.url() == "https://api.resend.com/emails"
            && request.has_header("authorization", "Bearer re_workspace_private_key")
            && request.has_header(
                "idempotency-key",
                &format!("newsletter-delivery-{campaign}-{subscriber}"),
            )
            && request.data()["from"] == "Workspace Newsletter <dispatch@news.example.test>"
            && request.data()["headers"]["List-Unsubscribe"]
                .as_str()
                .is_some_and(|link| link.starts_with("<https://hub.example.test/newsletters/unsubscribe/"))
            && request.data()["headers"]["List-Unsubscribe-Post"] == "List-Unsubscribe=One-Click"
    });
    Ok(())
}
