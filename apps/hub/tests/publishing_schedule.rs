use app::models::User;
use jiff::Timestamp;
use laravel::{
    db::{self, col},
    testing::prelude::*,
};

async fn create_workspace(app: &Application, owner: &User, name: &str) -> laravel::Result<uuid::Uuid> {
    app.post("/workspaces")
        .acting_as(owner)
        .json(json!({"name":name}))
        .await
        .assert_ok();
    Ok(db::table("workspaces")
        .filter(col("name").eq(name))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("posting workspace"))
}

async fn save_schedule(app: &Application, owner: &User, workspace: uuid::Uuid, time_zone: &str, local_time: &str) {
    app.post(format!("/w/{workspace}/publishing/schedule?network=linkedin"))
        .acting_as(owner)
        .form([
            ("time_zone", time_zone),
            ("enabled", "true"),
            ("slots[0][weekday]", "7"),
            ("slots[0][local_time]", local_time),
        ])
        .await
        .assert_redirect();
}

async fn queue_post(app: &Application, owner: &User, workspace: uuid::Uuid, request_key: &str) -> laravel::Result<i64> {
    app.post(format!("/w/{workspace}/publishing/posts?network=linkedin"))
        .acting_as(owner)
        .json(json!({
            "request_key":request_key,
            "action":"queue",
            "body":"Queued from the configured schedule",
            "expected_delivery_target":"simulated"
        }))
        .await
        .assert_ok();
    let post = db::table("posts")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("request_key").eq(request_key))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("queued post");
    Ok(db::table("publications")
        .filter(col("post_id").eq(post))
        .value::<i64>("due_at")
        .await?
        .expect("queued instant"))
}

#[laravel::test]
async fn publishing_schedule_defaults_to_empty_for_a_new_channel(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "New posting schedule").await?;

    app.get(format!("/w/{workspace}/publishing?view=preferences&network=linkedin"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Publishing")
        .equals("schedule.enabled", false)
        .equals("schedule.timeZone", "UTC")
        .equals("schedule.slots", json!([]));
    app.post(format!("/w/{workspace}/publishing/connect?network=linkedin"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(format!("/w/{workspace}/publishing/posts?network=linkedin"))
        .acting_as(&owner)
        .json(json!({"request_key":"no-posting-schedule","action":"queue","body":"No schedule","expected_delivery_target":"simulated"}))
        .await
        .assert_status(409);
    Ok(())
}

#[laravel::test]
async fn publishing_schedule_queue_uses_the_next_slot_for_the_selected_channel(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Queue schedule workspace").await?;
    let root = format!("/w/{workspace}/publishing");
    save_schedule(&app, &owner, workspace, "UTC", "23:59").await;
    app.post(format!("{root}/connect?network=linkedin"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(format!("{root}/posts?network=linkedin"))
        .acting_as(&owner)
        .json(json!({"request_key":"queue-from-schedule","action":"queue","body":"Queued from preferences","expected_delivery_target":"simulated"}))
        .await
        .assert_ok();
    let post = db::table("posts")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("request_key").eq("queue-from-schedule"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("queued post");
    let due_at = db::table("publications")
        .filter(col("post_id").eq(post))
        .value::<i64>("due_at")
        .await?
        .expect("scheduled instant");
    let state: String = db::table("publications")
        .filter(col("post_id").eq(post))
        .value("state")
        .await?
        .expect("scheduled state");
    let zone: String = db::table("publications")
        .filter(col("post_id").eq(post))
        .value("zone")
        .await?
        .expect("scheduled time zone");

    assert!(due_at > laravel::now().timestamp().as_second());
    assert_eq!(due_at.rem_euclid(86_400), 23 * 60 * 60 + 59 * 60);
    assert_eq!(state, "scheduled");
    assert_eq!(zone, "UTC");
    app.get(format!("{root}?view=preferences&network=threads"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("schedule.enabled", false);
    let stranger = User::factory().create().await?;
    app.post(format!("/w/{workspace}/publishing/schedule?network=linkedin"))
        .acting_as(&stranger)
        .form([
            ("time_zone", "UTC"),
            ("enabled", "true"),
            ("slots[0][weekday]", "7"),
            ("slots[0][local_time]", "23:59"),
        ])
        .await
        .assert_not_found();
    app.get(format!("{root}?view=queue&network=linkedin"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Publishing")
        .has_count("posts", 1)
        .equals("posts.0.state", "scheduled");
    Ok(())
}

#[laravel::test]
async fn publishing_schedule_rejects_invalid_time_zone_without_saving(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Invalid schedule workspace").await?;

    app.post(format!("/w/{workspace}/publishing/schedule?network=linkedin"))
        .acting_as(&owner)
        .form([
            ("time_zone", "Not/A-Time-Zone"),
            ("enabled", "true"),
            ("slots[0][weekday]", "7"),
            ("slots[0][local_time]", "23:59"),
        ])
        .await
        .assert_redirect();

    app.get(format!("/w/{workspace}/publishing?view=preferences&network=linkedin"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("schedule.enabled", false)
        .equals("schedule.slots", json!([]));
    Ok(())
}

#[laravel::test]
async fn publishing_schedule_skips_the_nonexistent_spring_forward_slot(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.travel_to("2024-03-10T05:00:00Z".parse::<Timestamp>().expect("valid timestamp"));
    let workspace = create_workspace(&app, &owner, "Spring schedule workspace").await?;
    app.post(format!("/w/{workspace}/publishing/connect?network=linkedin"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    save_schedule(&app, &owner, workspace, "America/New_York", "02:30").await;

    let due_at = queue_post(&app, &owner, workspace, "spring-forward-slot").await?;

    assert_eq!(
        Timestamp::from_second(due_at).expect("scheduled timestamp").to_string(),
        "2024-03-17T06:30:00Z"
    );
    Ok(())
}

#[laravel::test]
async fn publishing_schedule_skips_the_ambiguous_fall_back_slot(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.travel_to("2024-11-03T04:00:00Z".parse::<Timestamp>().expect("valid timestamp"));
    let workspace = create_workspace(&app, &owner, "Fall schedule workspace").await?;
    app.post(format!("/w/{workspace}/publishing/connect?network=linkedin"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    save_schedule(&app, &owner, workspace, "America/New_York", "01:30").await;

    let due_at = queue_post(&app, &owner, workspace, "fall-back-slot").await?;

    assert_eq!(
        Timestamp::from_second(due_at).expect("scheduled timestamp").to_string(),
        "2024-11-10T06:30:00Z"
    );
    Ok(())
}

#[laravel::test]
async fn publishing_page_lists_upcoming_slots_starting_with_the_queue_slot(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Upcoming slots workspace").await?;
    let root = format!("/w/{workspace}/publishing");
    app.get(format!("{root}?view=queue&network=linkedin"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("upcomingSlots", json!([]));

    save_schedule(&app, &owner, workspace, "UTC", "23:59").await;
    app.post(format!("{root}/connect?network=linkedin"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    let queued = queue_post(&app, &owner, workspace, "upcoming-slot-queue").await?;

    app.get(format!("{root}?view=queue&network=linkedin"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("upcomingSlots", 2)
        .equals("upcomingSlots.0", queued)
        .equals("upcomingSlots.1", queued + 7 * 86_400);
    app.get(format!("{root}?view=queue&network=threads"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("upcomingSlots", json!([]));
    Ok(())
}
