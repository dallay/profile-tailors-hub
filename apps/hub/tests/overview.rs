use app::models::User;
use laravel::{
    db::{self, col},
    testing::prelude::*,
};

#[laravel::test]
async fn dashboard_overview_uses_empty_states_without_product_activity(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&user)
        .json(json!({"name":"Overview empty state"}))
        .await
        .assert_ok();

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Dashboard")
        .equals("overview.suite.attention", json!([]))
        .equals("overview.suite.upcoming", json!([]))
        .equals("overview.suite.drafts", json!([]))
        .equals("overview.suite.performance", json!([]));
    Ok(())
}

#[laravel::test]
async fn dashboard_overview_summarizes_workspace_product_data_without_cross_workspace_leaks(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Overview product data"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Overview product data"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("overview workspace");
    let root = format!("/w/{workspace}");

    app.post(format!("{root}/publishing/posts"))
        .acting_as(&owner)
        .json(json!({"request_key":"overview-social","action":"save","body":"Social draft"}))
        .await
        .assert_ok();
    let post = db::table("posts")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("social draft");

    app.post(app::routes::web::urls::newsletter_campaigns(workspace)?)
        .acting_as(&owner)
        .form([("subject", "Newsletter draft"), ("body", "Draft content")])
        .await
        .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("newsletter draft");

    app.post(format!("{root}/links"))
        .acting_as(&owner)
        .json(json!({"slug":"overview-link","destination":"https://example.com"}))
        .await
        .assert_ok();
    let destination = app::links::application::resolve(
        &app::links::infrastructure::PostgresLinkStore,
        "overview-link",
        laravel::now().timestamp().as_second(),
    )
    .await?;
    assert_eq!(destination.as_deref(), Some("https://example.com/"));

    app.get("/")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Dashboard")
        .has_count("overview.suite.drafts", 2)
        .contains(
            "overview.suite.drafts",
            json!({
                "id":format!("social-{post}"),
                "product":"social",
                "title":"Social draft",
                "href":format!("{root}/publishing?network=linkedin")
            }),
        )
        .contains(
            "overview.suite.drafts",
            json!({
                "id":format!("newsletter-{campaign}"),
                "product":"newsletters",
                "title":"Newsletter draft",
                "href":format!("{root}/newsletters/campaigns/{campaign}")
            }),
        )
        .contains(
            "overview.suite.performance",
            json!({"id":"links-clicks","product":"links","value":1,"period":"all_time"}),
        );

    let other = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&other)
        .json(json!({"name":"Other overview workspace"}))
        .await
        .assert_ok();
    app.get("/")
        .acting_as(&other)
        .await
        .assert_inertia()
        .equals("overview.suite.attention", json!([]))
        .equals("overview.suite.upcoming", json!([]))
        .equals("overview.suite.drafts", json!([]))
        .equals("overview.suite.performance", json!([]));
    Ok(())
}

#[laravel::test]
async fn dashboard_overview_reports_upcoming_and_failed_social_posts(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Overview social states"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Overview social states"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("overview workspace");
    let root = format!("/w/{workspace}/publishing");
    app.post(format!("{root}/connect"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    let due = laravel::now().timestamp().as_second() + 2 * 60 * 60;
    app.post(format!("{root}/posts"))
        .acting_as(&owner)
        .json(json!({
            "request_key":"overview-scheduled",
            "action":"schedule",
            "body":"Upcoming social post",
            "due":due,
            "driver":"simulated",
            "expected_delivery_target":"simulated",
            "zone":"UTC"
        }))
        .await
        .assert_ok();
    let scheduled_post = db::table("posts")
        .filter(col("request_key").eq("overview-scheduled"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("scheduled post");
    app.post(format!("{root}/posts"))
        .acting_as(&owner)
        .json(json!({"request_key":"overview-failed","action":"save","body":"Failed social post"}))
        .await
        .assert_ok();
    let failed_post = db::table("posts")
        .filter(col("request_key").eq("overview-failed"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("failed post");
    app.post(format!("{root}/posts?network=threads"))
        .acting_as(&owner)
        .json(json!({"request_key":"overview-failed-threads","action":"save","body":"Failed Threads post"}))
        .await
        .assert_ok();
    let failed_threads_post = db::table("posts")
        .filter(col("request_key").eq("overview-failed-threads"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("failed Threads post");
    let owner_id = owner.id;
    db::transaction(async move |tx| {
        tx.query("UPDATE publications SET state='failed' WHERE post_id IN ($1,$2)")
            .bind(failed_post)
            .bind(failed_threads_post)
            .statement()
            .await?;
        tx.query(
            "UPDATE social_connections SET expires_at=$1 WHERE workspace_id=$2 AND user_id=$3 AND network='linkedin'",
        )
        .bind(laravel::now().timestamp().as_second() - 1)
        .bind(workspace)
        .bind(owner_id)
        .statement()
        .await?;
        Ok(())
    })
    .await?;

    app.get("/")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("overview.suite.upcoming", 1)
        .contains(
            "overview.suite.upcoming",
            json!({
                "id":format!("social-linkedin-{scheduled_post}"),
                "product":"social",
                "title":"Upcoming social post",
                "scheduledAt":due,
                "timeZone":"UTC",
                "href":format!("{root}?network=linkedin")
            }),
        )
        .contains(
            "overview.suite.attention",
            json!({
                "id":"social-failed-linkedin",
                "product":"social",
                "kind":"failed",
                "network":"linkedin",
                "count":1,
                "href":format!("/w/{workspace}/publishing?view=attention&network=linkedin")
            }),
        )
        .contains(
            "overview.suite.attention",
            json!({
                "id":"social-failed-threads",
                "product":"social",
                "kind":"failed",
                "network":"threads",
                "count":1,
                "href":format!("/w/{workspace}/publishing?view=attention&network=threads")
            }),
        )
        .contains(
            "overview.suite.attention",
            json!({
                "id":"social-linkedin-disconnected",
                "product":"social",
                "kind":"linkedin_disconnected",
                "count":1,
                "href":format!("/w/{workspace}/publishing?network=linkedin")
            }),
        );
    Ok(())
}

#[laravel::test]
async fn dashboard_overview_lists_social_drafts_but_not_ideas(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Overview social drafts"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Overview social drafts"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("overview workspace");
    let root = format!("/w/{workspace}/publishing");
    app.post(format!("/w/{workspace}/ideas"))
        .acting_as(&owner)
        .json(json!({"body":"Idea kept for later"}))
        .await
        .assert_ok();
    app.post(format!("{root}/posts"))
        .acting_as(&owner)
        .json(json!({"request_key":"overview-draft","action":"save","body":"Draft ready for review"}))
        .await
        .assert_ok();
    let draft = db::table("posts")
        .filter(col("request_key").eq("overview-draft"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("draft post");

    app.get("/").acting_as(&owner).await.assert_inertia().equals(
        "overview.suite.drafts",
        json!([{
            "id":format!("social-{draft}"),
            "product":"social",
            "title":"Draft ready for review",
            "href":format!("{root}?network=linkedin")
        }]),
    );
    Ok(())
}

#[laravel::test]
async fn dashboard_overview_counts_sent_newsletter_deliveries(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Newsletter performance overview"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Newsletter performance overview"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("overview workspace");
    app.post(app::routes::web::urls::newsletter_campaigns(workspace)?)
        .acting_as(&owner)
        .form([("subject", "Sent campaign"), ("body", "Campaign content")])
        .await
        .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("newsletter campaign");
    let publication = db::table("newsletter_publications")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("main publication");
    let subscriber = db::transaction(async move |tx| {
        let id: Option<uuid::Uuid> = tx
            .query(
                "INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at)
             VALUES($1,$2,'overview-subscriber@example.test','confirmed test consent',$3) RETURNING id",
            )
            .bind(workspace)
            .bind(publication)
            .bind(laravel::now().timestamp().as_second())
            .scalar()
            .await?;
        id.ok_or_else(|| laravel::abort(500))
    })
    .await?;
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_campaigns SET state='queued' WHERE id=$1")
            .bind(campaign)
            .statement()
            .await?;
        tx.query("INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,state,publication_id) SELECT $1,$2,'sent',publication_id FROM newsletter_campaigns WHERE id=$1")
            .bind(campaign)
            .bind(subscriber)
            .statement()
            .await?;
        Ok(())
    })
    .await?;

    app.get("/")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .contains(
            "overview.suite.performance",
            json!({"id":"newsletter-sent","product":"newsletters","value":1,"period":"all_time"}),
        )
        .has_count("overview.suite.performance", 1);
    Ok(())
}

#[laravel::test]
async fn dashboard_overview_counts_link_clicks_beyond_the_list_limit(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Link performance overview"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Link performance overview"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("overview workspace");
    db::transaction(async move |tx| {
        tx.query(
            "INSERT INTO short_links(workspace_id,slug,destination,clicks,created_at)
             SELECT $1,'overview-' || number::text,'https://example.test',1,$2
             FROM generate_series(1,201) AS link_numbers(number)",
        )
        .bind(workspace)
        .bind(laravel::now().timestamp().as_second())
        .statement()
        .await?;
        Ok(())
    })
    .await?;

    app.get("/")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .contains(
            "overview.suite.performance",
            json!({"id":"links-clicks","product":"links","value":201,"period":"all_time"}),
        )
        .has_count("overview.suite.performance", 1);
    Ok(())
}
