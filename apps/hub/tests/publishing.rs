use app::{models::User, publishing::worker};
use laravel::{
    db::{self, col},
    testing::prelude::*,
};

#[laravel::test]
async fn publishing_is_private_and_scheduled_delivery_is_idempotent(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Studio"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Studio"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let root = format!("/w/{workspace}/publishing");
    let posts = format!("{root}/posts");
    app.get(&root).await.assert_redirect();
    app.get(&root).acting_as(&stranger).await.assert_not_found();
    app.post(format!("{root}/connect"))
        .acting_as(&stranger)
        .json(json!({}))
        .await
        .assert_not_found();
    let page = app.get(&root).acting_as(&owner).await;
    // The page lives in features/social, outside the pages directory the Inertia assertion knows.
    assert!(page.text().contains(r#""component":"social\/Publishing""#));
    page.assert_inertia().has("posts");
    app.post(&posts)
        .acting_as(&owner)
        .json(json!({"request_key":"one","action":"save","body":" "}))
        .await
        .assert_status(422);
    app.post(&posts)
        .acting_as(&owner)
        .json(json!({"request_key":"one","action":"save","body":"One"}))
        .await
        .assert_ok();
    app.post(&posts)
        .acting_as(&owner)
        .json(json!({"request_key":"one","action":"save","body":"One"}))
        .await
        .assert_status(409);
    let post = db::table("posts").filter(col("workspace_id").eq(workspace));
    let id = post.clone().value::<uuid::Uuid>("id").await?.unwrap();
    let revision = post.value::<i64>("revision").await?.unwrap();
    let due = laravel::now().timestamp().as_second() + 300;
    let input = json!({"driver":"simulated","expected_delivery_target":"simulated","action":"schedule","id":id,"revision":revision,"body":"One","due":due,"zone":"Europe/Madrid"});
    app.post(&posts)
        .acting_as(&stranger)
        .json(input.clone())
        .await
        .assert_not_found();
    app.post(&posts)
        .acting_as(&owner)
        .json(input.clone())
        .await
        .assert_status(409);
    app.post(format!("{root}/connect"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(&posts).acting_as(&owner).json(input.clone()).await.assert_ok();
    app.post(&posts).acting_as(&owner).json(input).await.assert_status(409);
    worker::process(id).await?;
    app.assert_database_count("publication_attempts", 0).await;
    app.travel(6.minutes());
    worker::dispatch_due().await?;
    worker::process(id).await?;
    app.assert_database_count("publication_attempts", 1).await;
    app.assert_database_has(
        "publications",
        json!({"post_id":id,"state":"published","external_id":format!("simulated:{id}")}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn a_queued_post_fails_closed_when_its_delivery_target_changes(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Target Studio"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Target Studio"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let root = format!("/w/{workspace}/publishing");
    app.post(format!("{root}/connect"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    let due = laravel::now().timestamp().as_second() + 300;
    app.post(format!("{root}/posts"))
        .acting_as(&owner)
        .json(json!({
            "action":"schedule",
            "body":"Target-bound post",
            "due":due,
            "driver":"simulated",
            "expected_delivery_target":"simulated",
            "request_key":"target-change",
            "zone":"UTC"
        }))
        .await
        .assert_ok();
    let id = db::table("posts")
        .filter(col("request_key").eq("target-change"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let target: String = db::table("publications")
        .filter(col("post_id").eq(id))
        .value("delivery_target")
        .await?
        .unwrap();
    assert_eq!(target, "simulated");

    db::transaction(async move |tx| {
        tx.query("UPDATE publications SET delivery_target='live' WHERE post_id=$1")
            .bind(id)
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    app.travel(6.minutes());
    worker::process(id).await?;

    app.assert_database_has(
        "publications",
        json!({"post_id":id,"state":"failed","error":"target_changed"}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn scheduling_rejects_a_connection_from_another_delivery_target(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Connection Target Studio"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Connection Target Studio"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let root = format!("/w/{workspace}/publishing");
    app.post(format!("{root}/connect"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    db::transaction(async move |tx| {
        tx.query("UPDATE social_connections SET delivery_target='live' WHERE workspace_id=$1")
            .bind(workspace)
            .statement()
            .await?;
        Ok(())
    })
    .await?;

    let due = laravel::now().timestamp().as_second() + 300;
    app.post(format!("{root}/posts"))
        .acting_as(&owner)
        .json(json!({
            "action":"schedule",
            "body":"Must reconnect for this target",
            "due":due,
            "driver":"simulated",
            "expected_delivery_target":"simulated",
            "request_key":"wrong-connection-target",
            "zone":"UTC"
        }))
        .await
        .assert_status(409);

    app.assert_database_count("publications", 0).await;
    Ok(())
}

#[laravel::test]
async fn concurrent_workers_claim_a_publication_once(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Concurrent Studio"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Concurrent Studio"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let root = format!("/w/{workspace}/publishing");
    app.post(format!("{root}/connect"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    let due = laravel::now().timestamp().as_second() + 300;
    app.post(format!("{root}/posts"))
        .acting_as(&owner)
        .json(json!({
            "action":"schedule",
            "body":"One simulated post",
            "due":due,
            "driver":"simulated",
            "expected_delivery_target":"simulated",
            "request_key":"concurrent-claim",
            "zone":"UTC"
        }))
        .await
        .assert_ok();
    let id = db::table("posts")
        .filter(col("request_key").eq("concurrent-claim"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();

    app.travel(6.minutes());
    let (first, second) = tokio::join!(worker::process(id), worker::process(id));
    first?;
    second?;

    app.assert_database_count("publication_attempts", 1).await;
    app.assert_database_has(
        "publications",
        json!({"post_id":id,"state":"published","external_id":format!("simulated:{id}")}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn cancelled_disconnected_and_interrupted_posts_are_not_sent(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Private"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Private"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let root = format!("/w/{workspace}/publishing");
    app.post(format!("{root}/connect"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    let due = laravel::now().timestamp().as_second() + 300;
    let mut interrupted = None;
    for key in ["cancel", "interrupt", "disconnect"] {
        let input = json!({"driver":"simulated","expected_delivery_target":"simulated","action":"schedule","body":key,"due":due,"request_key":key});
        app.post(format!("{root}/posts"))
            .acting_as(&owner)
            .json(input)
            .await
            .assert_ok();
        let post = db::table("posts").filter(col("request_key").eq(key));
        let id = post.clone().value::<uuid::Uuid>("id").await?.unwrap();
        let revision = post.value::<i64>("revision").await?.unwrap();
        match key {
            "cancel" => {
                app.post(format!("{root}/posts"))
                    .acting_as(&owner)
                    .json(json!({"action":"cancel","id":id,"revision":revision}))
                    .await
                    .assert_ok();
            }
            "interrupt" => {
                interrupted = Some(id);
                db::transaction(async move |tx| {
                    tx.query("UPDATE publications SET state='publishing',attempts=1,claimed_at=$1 WHERE post_id=$2")
                        .bind(due)
                        .bind(id)
                        .statement()
                        .await?;
                    tx.query("INSERT INTO publication_attempts VALUES($1,1,$2,'publishing')")
                        .bind(id)
                        .bind(due)
                        .statement()
                        .await?;
                    Ok(())
                })
                .await?;
            }
            _ => {
                app.post(format!("{root}/disconnect"))
                    .acting_as(&owner)
                    .json(json!({}))
                    .await
                    .assert_ok();
            }
        }
        if key != "interrupt" {
            app.assert_database_has("publications", json!({"state":"cancelled","post_id":id}))
                .await;
        }
    }
    app.travel(12.minutes());
    worker::dispatch_due().await?;
    app.assert_database_count("social_connections", 0).await;
    app.assert_database_count("publication_attempts", 1).await;
    app.assert_database_has("publication_attempts", json!({"outcome":"uncertain"}))
        .await;
    app.assert_database_has("publications", json!({"state":"uncertain"}))
        .await;
    let interrupted = interrupted.expect("the interrupted publication is recorded");
    worker::dispatch_due().await?;
    worker::process(interrupted).await?;
    app.assert_database_count("publication_attempts", 1).await;
    Ok(())
}

#[laravel::test]
async fn publishing_actions_reject_a_stale_expected_delivery_target(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Stale target workspace"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Stale target workspace"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let root = format!("/w/{workspace}/publishing");
    app.post(format!("{root}/connect"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(format!("{root}/schedule"))
        .acting_as(&owner)
        .form([
            ("time_zone", "UTC"),
            ("enabled", "true"),
            ("slots[0][weekday]", "7"),
            ("slots[0][local_time]", "23:59"),
        ])
        .await
        .assert_redirect();

    let due = laravel::now().timestamp().as_second() + 300;
    for action in ["publish", "schedule", "queue"] {
        app.post(format!("{root}/posts"))
            .acting_as(&owner)
            .json(json!({
                "action":action,
                "body":"Keep this post on the intended destination",
                "due":due,
                "driver":"simulated",
                "expected_delivery_target":"wiremock",
                "request_key":format!("stale-{action}"),
                "zone":"UTC"
            }))
            .await
            .assert_status(409);
    }

    app.assert_database_count("publications", 0).await;
    Ok(())
}

#[laravel::test]
async fn resetting_a_mocked_post_clears_its_external_reference(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Mocked reference workspace"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Mocked reference workspace"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let root = format!("/w/{workspace}/publishing");
    app.post(format!("{root}/connect"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(format!("{root}/posts"))
        .acting_as(&owner)
        .json(json!({"action":"save","body":"Draft","request_key":"mocked-reference"}))
        .await
        .assert_ok();
    let post = db::table("posts").filter(col("request_key").eq("mocked-reference"));
    let id = post.clone().value::<uuid::Uuid>("id").await?.unwrap();
    let revision = post.value::<i64>("revision").await?.unwrap();
    db::transaction(async move |tx| {
        tx.query("UPDATE publications SET state='mocked',external_id='mock-publication-id' WHERE post_id=$1")
            .bind(id)
            .statement()
            .await?;
        Ok(())
    })
    .await?;

    app.post(format!("{root}/posts"))
        .acting_as(&owner)
        .json(json!({"action":"save","body":"Revised draft","id":id,"revision":revision}))
        .await
        .assert_ok();
    app.assert_database_has("publications", json!({"post_id":id,"state":"draft","external_id":null}))
        .await;

    let revision = db::table("posts")
        .filter(col("id").eq(id))
        .value::<i64>("revision")
        .await?
        .unwrap();
    db::transaction(async move |tx| {
        tx.query("UPDATE publications SET state='mocked',external_id='mock-publication-id' WHERE post_id=$1")
            .bind(id)
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    let due = laravel::now().timestamp().as_second() + 300;
    app.post(format!("{root}/posts"))
        .acting_as(&owner)
        .json(json!({
            "action":"schedule",
            "body":"Scheduled again",
            "driver":"simulated",
            "due":due,
            "expected_delivery_target":"simulated",
            "id":id,
            "revision":revision,
            "zone":"UTC"
        }))
        .await
        .assert_ok();
    app.assert_database_has(
        "publications",
        json!({"post_id":id,"state":"scheduled","external_id":null}),
    )
    .await;
    Ok(())
}
