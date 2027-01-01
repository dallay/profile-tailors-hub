//! Products switched off for everyone or for one workspace: which value wins, what stops answering,
//! and what keeps working for people who never open the app.

mod newsletter_support;
mod support;

use app::{models::User, publishing::worker, routes::web::urls};
use laravel::{
    db::{self, col, values},
    http::StatusCode,
    testing::prelude::*,
};
use newsletter_support::{fixture, review_and_send, subscribe};
use support::create_workspace;

const PRODUCTS: [(&str, &str); 5] = [
    ("ideas", "ideas"),
    ("social", "publishing"),
    ("newsletters", "newsletters"),
    ("feedback", "feedback"),
    ("links", "links"),
];

/// Routes inside a workspace that answer whatever products are on: Ideas and Social share them.
const SHARED_SEGMENTS: [&str; 2] = ["media", "unsplash-photos"];

async fn switch(feature: &str, workspace: Option<uuid::Uuid>, enabled: bool) -> laravel::Result<()> {
    db::table("feature_switches")
        .insert(values! { feature: feature, workspace_id: workspace, enabled: enabled, updated_at: 1_i64 })
        .await?;
    Ok(())
}

async fn page(app: &Application, user: &User, workspace: uuid::Uuid, segment: &str) -> StatusCode {
    app.get(format!("/w/{workspace}/{segment}"))
        .acting_as(user)
        .await
        .status()
}

#[laravel::test]
async fn every_product_is_on_until_someone_switches_it_off(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Untouched").await?;

    for (feature, segment) in PRODUCTS {
        assert_eq!(
            page(&app, &owner, workspace, segment).await,
            StatusCode::OK,
            "{feature}"
        );
    }
    let props = app.get("/").acting_as(&owner).await.assert_inertia();
    for (feature, _) in PRODUCTS {
        props.equals(&format!("features.{feature}"), true);
    }
    Ok(())
}

#[laravel::test]
async fn a_product_switched_off_answers_404_and_only_that_product(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "One at a time").await?;

    for (off, _) in PRODUCTS {
        db::table("feature_switches").delete().await?;
        switch(off, None, false).await?;
        for (feature, segment) in PRODUCTS {
            let expected = if feature == off {
                StatusCode::NOT_FOUND
            } else {
                StatusCode::OK
            };
            assert_eq!(
                page(&app, &owner, workspace, segment).await,
                expected,
                "{feature} with {off} off"
            );
        }
    }
    Ok(())
}

#[laravel::test]
async fn a_workspace_exception_wins_over_the_value_for_everyone(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let beta = create_workspace(&app, &owner, "Beta").await?;
    let other = create_workspace(&app, &owner, "Other").await?;

    switch("ideas", None, false).await?;
    switch("ideas", Some(beta), true).await?;
    switch("links", Some(other), false).await?;
    assert_eq!(page(&app, &owner, beta, "ideas").await, StatusCode::OK);
    assert_eq!(page(&app, &owner, other, "ideas").await, StatusCode::NOT_FOUND);
    assert_eq!(page(&app, &owner, beta, "links").await, StatusCode::OK);
    assert_eq!(page(&app, &owner, other, "links").await, StatusCode::NOT_FOUND);

    // Without its exception the workspace follows everyone again.
    db::table("feature_switches")
        .filter(col("workspace_id").eq(beta))
        .delete()
        .await?;
    assert_eq!(page(&app, &owner, beta, "ideas").await, StatusCode::NOT_FOUND);
    Ok(())
}

#[laravel::test]
async fn writes_to_a_product_switched_off_change_nothing(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "No writes").await?;
    app.get(format!("/w/{workspace}/newsletters"))
        .acting_as(&owner)
        .await
        .assert_ok();
    let publication = db::table("newsletter_publications")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("publication");
    let segments = format!("newsletters/segments?publicationId={publication}");
    let writes = [
        (
            "ideas",
            "ideas/tags",
            json!({"name":"Later","color":"blue"}),
            "idea_tags",
        ),
        (
            "social",
            "publishing/posts?network=linkedin",
            json!({"action":"save","request_key":"off","body":"Hidden"}),
            "posts",
        ),
        (
            "newsletters",
            segments.as_str(),
            json!({"name":"Hidden","status":"subscribed","consent_source":"Signup"}),
            "newsletter_segments",
        ),
        (
            "links",
            "links/collections",
            json!({"name":"Hidden"}),
            "link_collections",
        ),
    ];
    for (feature, path, body, table) in writes {
        switch(feature, None, false).await?;
        let write = || {
            app.post(format!("/w/{workspace}/{path}"))
                .acting_as(&owner)
                .header("X-Inertia", "true")
                .json(body.clone())
        };
        write().await.assert_not_found();
        app.assert_database_count(table, 0).await;

        // The same request is valid once the product is back on.
        db::table("feature_switches").delete().await?;
        let status = write().await.status();
        assert!(status.is_success() || status.is_redirection(), "{feature}: {status}");
        app.assert_database_count(table, 1).await;
    }
    Ok(())
}

/// A new workspace route must say which product it belongs to, or be listed as shared.
#[laravel::test]
async fn every_workspace_route_belongs_to_a_product_or_is_shared(app: Application) -> laravel::Result<()> {
    let mut guarded = 0;
    for route in app.routes().iter() {
        let Some(rest) = route.uri.strip_prefix("/w/{workspace}/") else {
            continue;
        };
        let segment = rest.split('/').next().unwrap_or_default();
        let guard = route.middleware.iter().any(|name| name.contains("require_feature"));
        assert_ne!(
            guard,
            SHARED_SEGMENTS.contains(&segment),
            "{:?} {}",
            route.methods,
            route.uri
        );
        guarded += usize::from(guard);
    }
    assert!(guarded > 50, "only {guarded} guarded routes were found");
    Ok(())
}

#[laravel::test]
async fn pages_share_the_products_of_the_workspace_they_show(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let first = create_workspace(&app, &owner, "First").await?;
    let second = create_workspace(&app, &owner, "Second").await?;
    switch("social", Some(second), false).await?;

    for (workspace, social) in [(first, true), (second, false), (first, true)] {
        // The address names the workspace, whichever one was open before.
        app.get(format!("/w/{workspace}/links"))
            .acting_as(&owner)
            .await
            .assert_inertia()
            .equals("activeWorkspace.id", workspace.to_string())
            .equals("features.social", social);
        app.get(format!("/workspaces/{workspace}"))
            .acting_as(&owner)
            .await
            .assert_inertia()
            .equals("activeWorkspace.id", workspace.to_string())
            .equals("features.social", social);
    }
    app.get("/login").await.assert_inertia().missing("features.social");
    Ok(())
}

#[laravel::test]
async fn the_dashboard_leaves_out_products_switched_off(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Dashboard").await?;
    app.post(format!("/w/{workspace}/publishing/posts?network=linkedin"))
        .acting_as(&owner)
        .json(json!({"action":"save","request_key":"draft","body":"A draft"}))
        .await
        .assert_ok();
    switch("social", Some(workspace), false).await?;

    app.post(format!("/workspaces/{workspace}/select"))
        .acting_as(&owner)
        .await;
    app.get("/")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("activeWorkspace.id", workspace.to_string())
        .has_count("overview.suite.drafts", 0)
        .has_count("overview.suite.quickActions", 3)
        .equals("overview.suite.quickActions.0.product", "newsletters");
    Ok(())
}

#[laravel::test]
async fn scheduled_posts_still_go_out_with_social_off(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Scheduled").await?;
    app.post(format!("/w/{workspace}/publishing/connect?network=linkedin"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(format!("/w/{workspace}/publishing/posts?network=linkedin"))
        .acting_as(&owner)
        .json(json!({
            "request_key":"due","action":"schedule","body":"Going out",
            "due":laravel::now().timestamp().as_second() + 60,"zone":"UTC",
            "driver":"simulated","expected_delivery_target":"simulated"
        }))
        .await
        .assert_ok();
    switch("social", None, false).await?;

    let post = db::table("posts")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("post");
    app.travel(2.minutes());
    worker::process(post).await?;
    app.assert_database_has("publications", json!({"post_id": post, "state": "published"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn queued_issues_and_public_newsletter_pages_keep_working(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Letters").await?;
    subscribe(&app, &f.owner, f.workspace, f.main, "reader@example.test").await;
    app.post(format!(
        "/w/{}/newsletters/campaigns?publicationId={}",
        f.workspace, f.main
    ))
    .acting_as(&f.owner)
    .header("X-Inertia", "true")
    .form([("subject", "Issue"), ("body", "Hello")])
    .await
    .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(f.workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("campaign");
    review_and_send(&app, &f.owner, f.workspace, f.main, campaign, 1).await;
    switch("newsletters", None, false).await?;

    app.command("newsletters:dispatch").await.assert_successful();
    app.assert_database_missing(
        "newsletter_deliveries",
        json!({"campaign_id": campaign, "state": "pending"}),
    )
    .await;
    app.get(urls::newsletter_subscribe_form(f.workspace)?).await.assert_ok();
    app.get(urls::newsletter_unsubscribe_form("not-a-link")?)
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn the_table_keeps_one_value_per_feature_and_forgets_deleted_workspaces(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Gone").await?;
    for scope in [None, Some(workspace)] {
        switch("ideas", scope, false).await?;
        let twice: laravel::Result<()> = db::transaction(async move |_tx| switch("ideas", scope, true).await).await;
        assert!(twice.is_err(), "a second value for {scope:?} was stored");
    }
    // A name this release does not know is left alone, so a rolled back binary still serves pages.
    switch("from-the-future", None, false).await?;
    assert_eq!(page(&app, &owner, workspace, "links").await, StatusCode::OK);

    db::table("workspaces").filter(col("id").eq(workspace)).delete().await?;
    app.assert_database_count("feature_switches", 2).await;
    Ok(())
}
