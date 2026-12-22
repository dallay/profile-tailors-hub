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

const WEEK: i64 = 7 * 86_400;

/// The weekly Sunday 23:59 UTC slot that `save_schedule(.., "UTC", "23:59")` creates.
fn first_sunday_slot() -> i64 {
    let now = laravel::now().timestamp().as_second();
    let midnight = now - now.rem_euclid(86_400);
    (0..8)
        .map(|day| midnight + day * 86_400 + 23 * 3_600 + 59 * 60)
        .find(|slot| *slot > now && (slot.div_euclid(86_400) + 3).rem_euclid(7) == 6)
        .expect("a Sunday slot within a week")
}

fn queue_request(key: &str) -> serde_json::Value {
    json!({
        "request_key":key,
        "action":"queue",
        "body":"Queued into a free slot",
        "driver":"simulated",
        "expected_delivery_target":"simulated"
    })
}

async fn due_for(request_key: &str) -> laravel::Result<i64> {
    let post = db::table("posts")
        .filter(col("request_key").eq(request_key))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("post for request key");
    Ok(db::table("publications")
        .filter(col("post_id").eq(post))
        .value::<i64>("due_at")
        .await?
        .expect("due instant"))
}

async fn queue_ready_workspace(app: &Application, owner: &User, name: &str) -> laravel::Result<uuid::Uuid> {
    let workspace = create_workspace(app, owner, name).await?;
    save_schedule(app, owner, workspace, "UTC", "23:59").await;
    app.post(format!("/w/{workspace}/publishing/connect?network=linkedin"))
        .acting_as(owner)
        .json(json!({}))
        .await
        .assert_ok();
    Ok(workspace)
}

#[laravel::test]
async fn queue_skips_occupied_slots_and_reports_when_none_is_free(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = queue_ready_workspace(&app, &owner, "Free slot workspace").await?;
    let slot = first_sunday_slot();

    assert_eq!(queue_post(&app, &owner, workspace, "free-slot-first").await?, slot);
    assert_eq!(
        queue_post(&app, &owner, workspace, "free-slot-second").await?,
        slot + WEEK
    );
    app.post(format!("/w/{workspace}/publishing/posts?network=linkedin"))
        .acting_as(&owner)
        .json(queue_request("free-slot-third"))
        .await
        .assert_status(422)
        .assert_see("No free posting slot in the next 14 days.");

    app.assert_database_count("posts", 2).await;
    assert_eq!(due_for("free-slot-first").await?, slot);
    assert_eq!(due_for("free-slot-second").await?, slot + WEEK);
    Ok(())
}

#[laravel::test]
async fn queue_skips_an_exactly_scheduled_slot_without_moving_it(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = queue_ready_workspace(&app, &owner, "Exact slot workspace").await?;
    let slot = first_sunday_slot();
    let root = format!("/w/{workspace}/publishing/posts?network=linkedin");
    for key in ["exact-slot-one", "exact-slot-two"] {
        app.post(&root)
            .acting_as(&owner)
            .json(json!({
                "request_key":key,
                "action":"schedule",
                "body":"Scheduled at an exact time",
                "due":slot,
                "zone":"UTC",
                "driver":"simulated",
                "expected_delivery_target":"simulated"
            }))
            .await
            .assert_ok();
    }

    assert_eq!(
        queue_post(&app, &owner, workspace, "after-exact-slot").await?,
        slot + WEEK
    );
    assert_eq!(due_for("exact-slot-one").await?, slot);
    assert_eq!(due_for("exact-slot-two").await?, slot);
    Ok(())
}

#[laravel::test]
async fn queue_retries_keep_the_allocated_slot(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = queue_ready_workspace(&app, &owner, "Queue retry workspace").await?;
    let slot = first_sunday_slot();
    assert_eq!(queue_post(&app, &owner, workspace, "queue-retry").await?, slot);

    app.post(format!("/w/{workspace}/publishing/posts?network=linkedin"))
        .acting_as(&owner)
        .json(queue_request("queue-retry"))
        .await
        .assert_status(409);

    app.assert_database_count("posts", 1).await;
    assert_eq!(due_for("queue-retry").await?, slot);
    assert_eq!(queue_post(&app, &owner, workspace, "after-retry").await?, slot + WEEK);
    Ok(())
}

#[laravel::test]
async fn simultaneous_queue_requests_take_different_slots(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = queue_ready_workspace(&app, &owner, "Simultaneous queue workspace").await?;
    let slot = first_sunday_slot();
    let root = format!("/w/{workspace}/publishing/posts?network=linkedin");

    let (first, second) = tokio::join!(
        std::future::IntoFuture::into_future(app.post(&root).acting_as(&owner).json(queue_request("simultaneous-a"))),
        std::future::IntoFuture::into_future(app.post(&root).acting_as(&owner).json(queue_request("simultaneous-b"))),
    );
    first.assert_ok();
    second.assert_ok();

    let mut dues = [due_for("simultaneous-a").await?, due_for("simultaneous-b").await?];
    dues.sort_unstable();
    assert_eq!(dues, [slot, slot + WEEK]);
    Ok(())
}

#[laravel::test]
async fn queue_occupancy_is_scoped_to_the_channel_and_workspace(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let first = queue_ready_workspace(&app, &owner, "Occupied workspace").await?;
    let second = queue_ready_workspace(&app, &owner, "Separate workspace").await?;
    let slot = first_sunday_slot();
    assert_eq!(queue_post(&app, &owner, first, "occupies-first-workspace").await?, slot);

    let owner_id = owner.id;
    db::transaction(async move |tx| {
        let post: uuid::Uuid = tx
            .query(
                "INSERT INTO posts(workspace_id,user_id,body,request_key,network)
                 VALUES($1,$2,'Threads post','threads-occupant','threads') RETURNING id",
            )
            .bind(second)
            .bind(owner_id)
            .scalar()
            .await?
            .expect("threads post");
        tx.query("INSERT INTO publications(post_id,state,due_at,zone) VALUES($1,'scheduled',$2,'UTC')")
            .bind(post)
            .bind(slot)
            .statement()
            .await?;
        Ok(())
    })
    .await?;

    assert_eq!(
        queue_post(&app, &owner, second, "separate-workspace-queue").await?,
        slot
    );
    Ok(())
}
