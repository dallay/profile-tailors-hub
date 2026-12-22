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
    mail.assert_queued_where::<laravel::mail::Message>(|queued| {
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
