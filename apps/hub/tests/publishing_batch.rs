mod support;

use app::{models::User, publishing::worker};
use laravel::{
    db::{self, col, values},
    testing::prelude::*,
};
use support::create_workspace;

async fn connect_channel(app: &Application, workspace: uuid::Uuid, user: &User, network: &str) {
    app.post(format!("/w/{workspace}/publishing/connect?network={network}"))
        .acting_as(user)
        .json(json!({}))
        .await
        .assert_ok();
}

async fn save_schedule(app: &Application, workspace: uuid::Uuid, user: &User, network: &str) {
    app.post(format!("/w/{workspace}/publishing/schedule?network={network}"))
        .acting_as(user)
        .form([
            ("time_zone", "UTC"),
            ("enabled", "true"),
            ("slots[0][weekday]", "1"),
            ("slots[0][local_time]", "09:00"),
            ("slots[1][weekday]", "3"),
            ("slots[1][local_time]", "14:00"),
            ("slots[2][weekday]", "5"),
            ("slots[2][local_time]", "17:00"),
        ])
        .await
        .assert_redirect();
}

#[laravel::test]
async fn index_exposes_metadata_for_all_supported_channels(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Channel Meta").await?;
    connect_channel(&app, workspace, &owner, "linkedin").await;

    let response = app
        .get(format!("/w/{workspace}/publishing?network=all"))
        .acting_as(&owner)
        .await;
    let inertia = response.assert_inertia();
    assert_eq!(inertia.prop("network").unwrap(), &json!("all"));
    let channels = inertia.prop("channels").expect("channels prop");
    assert_eq!(channels["linkedin"]["connected"], json!(true));
    assert_eq!(channels["linkedin"]["capabilities"]["maxCharacters"], json!(3000));
    assert_eq!(channels["threads"]["connected"], json!(false));
    assert_eq!(channels["threads"]["capabilities"]["maxCharacters"], json!(500));
    Ok(())
}

#[laravel::test]
async fn batch_creates_independent_posts_with_overrides_shared_media_and_allows_media_removal(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Batch Drafts").await?;

    db::table("media_blobs")
        .insert(values! {
            workspace_id: workspace,
            digest: "abc123",
            content: vec![0x89_u8, 0x50, 0x4e, 0x47],
            mime: "image/png",
        })
        .await?;
    db::table("media_files")
        .insert(values! {
            workspace_id: workspace,
            user_id: owner.id,
            created_by: owner.id,
            visibility: "workspace",
            digest: "abc123",
            name: "shared.png",
        })
        .await?;
    let media_id = db::table("media_files")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();

    let batch_url = format!("/w/{workspace}/publishing/posts/batch");
    let response = app
        .post(&batch_url)
        .acting_as(&owner)
        .json(json!({
            "request_key": "launch-announcement",
            "action": "save",
            "media_id": media_id,
            "channels": [
                { "network": "linkedin", "body": "Long form LinkedIn launch update" },
                { "network": "threads", "body": "Short Threads launch update" }
            ]
        }))
        .await;
    response.assert_ok();
    let payload: serde_json::Value = response.json();
    let created = payload["posts"].as_array().expect("created posts array");
    assert_eq!(created.len(), 2);

    app.assert_database_count("posts", 2).await;
    app.assert_database_count("publications", 2).await;
    app.assert_database_has(
        "posts",
        json!({
            "workspace_id": workspace,
            "network": "linkedin",
            "body": "Long form LinkedIn launch update",
            "media_id": media_id,
            "request_key": "launch-announcement:linkedin",
        }),
    )
    .await;
    app.assert_database_has(
        "posts",
        json!({
            "workspace_id": workspace,
            "network": "threads",
            "body": "Short Threads launch update",
            "media_id": media_id,
            "request_key": "launch-announcement:threads",
        }),
    )
    .await;

    // Repeating the same batch request_key fails with 409 and does not create extra rows.
    app.post(&batch_url)
        .acting_as(&owner)
        .json(json!({
            "request_key": "launch-announcement",
            "action": "save",
            "channels": [
                { "network": "linkedin", "body": "Long form LinkedIn launch update" },
                { "network": "threads", "body": "Short Threads launch update" }
            ]
        }))
        .await
        .assert_status(409);
    app.assert_database_count("posts", 2).await;

    // Editing one post to remove its image clears media_id without affecting the other channel's post.
    let linkedin_id = db::table("posts")
        .filter(col("request_key").eq("launch-announcement:linkedin"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let linkedin_rev = db::table("posts")
        .filter(col("id").eq(linkedin_id))
        .value::<i64>("revision")
        .await?
        .unwrap();

    app.post(format!("/w/{workspace}/publishing/posts?network=linkedin"))
        .acting_as(&owner)
        .json(json!({
            "action": "save",
            "id": linkedin_id,
            "revision": linkedin_rev,
            "body": "Updated LinkedIn draft without image",
            "media_id": null,
        }))
        .await
        .assert_ok();

    app.assert_database_has(
        "posts",
        json!({
            "id": linkedin_id,
            "body": "Updated LinkedIn draft without image",
            "media_id": null,
        }),
    )
    .await;
    app.assert_database_has(
        "posts",
        json!({
            "request_key": "launch-announcement:threads",
            "media_id": media_id,
        }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn batch_rolls_back_completely_when_any_channel_fails_validation_or_connection(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Atomic Rollback").await?;
    connect_channel(&app, workspace, &owner, "linkedin").await;

    let batch_url = format!("/w/{workspace}/publishing/posts/batch");

    // 1. LinkedIn valid (600 chars), Threads invalid (> 500 chars) on delivery -> 422 and 0 rows persisted.
    let over_threads = "a".repeat(600);
    let delivery_due = laravel::now().timestamp().as_second() + 600;
    let response = app
        .post(&batch_url)
        .acting_as(&owner)
        .json(json!({
            "request_key": "too-long-threads",
            "action": "schedule",
            "due": delivery_due,
            "zone": "UTC",
            "channels": [
                { "network": "linkedin", "body": over_threads, "driver": "simulated", "expected_delivery_target": "simulated" },
                { "network": "threads", "body": over_threads, "driver": "simulated", "expected_delivery_target": "simulated" }
            ]
        }))
        .await;
    response.assert_status(422);
    let payload: serde_json::Value = response.json();
    assert!(
        payload["errors"]["threads"].is_array(),
        "expected per-channel error for threads: {payload}"
    );
    app.assert_database_count("posts", 0).await;
    app.assert_database_count("publications", 0).await;

    // 2. LinkedIn connected, Threads disconnected -> publish/schedule fails with 409 and 0 rows persisted.
    let due = laravel::now().timestamp().as_second() + 600;
    let response = app
        .post(&batch_url)
        .acting_as(&owner)
        .json(json!({
            "request_key": "partial-connection",
            "action": "schedule",
            "due": due,
            "zone": "UTC",
            "channels": [
                { "network": "linkedin", "body": "Ready on LinkedIn", "driver": "simulated", "expected_delivery_target": "simulated" },
                { "network": "threads", "body": "Not connected on Threads", "driver": "simulated", "expected_delivery_target": "simulated" }
            ]
        }))
        .await;
    response.assert_status(409);
    let payload: serde_json::Value = response.json();
    assert!(
        payload["errors"]["threads"].is_array(),
        "expected per-channel connection error for threads: {payload}"
    );
    app.assert_database_count("posts", 0).await;
    app.assert_database_count("publications", 0).await;

    // 3. Duplicate channel in payload -> 422 and 0 rows persisted.
    app.post(&batch_url)
        .acting_as(&owner)
        .json(json!({
            "request_key": "dup-channel",
            "action": "save",
            "channels": [
                { "network": "linkedin", "body": "First" },
                { "network": "linkedin", "body": "Second" }
            ]
        }))
        .await
        .assert_status(422);
    app.assert_database_count("posts", 0).await;
    Ok(())
}

#[laravel::test]
async fn batch_allocates_queue_slots_across_channels_and_rolls_back_when_one_has_no_slot(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Batch Queue").await?;
    connect_channel(&app, workspace, &owner, "linkedin").await;
    connect_channel(&app, workspace, &owner, "threads").await;
    save_schedule(&app, workspace, &owner, "linkedin").await;

    let batch_url = format!("/w/{workspace}/publishing/posts/batch");

    // Threads has no schedule enabled yet -> queuing to both rolls back completely.
    let response = app
        .post(&batch_url)
        .acting_as(&owner)
        .json(json!({
            "request_key": "queue-missing-threads-schedule",
            "action": "queue",
            "channels": [
                { "network": "linkedin", "body": "Queued LinkedIn", "expected_delivery_target": "simulated" },
                { "network": "threads", "body": "Queued Threads", "expected_delivery_target": "simulated" }
            ]
        }))
        .await;
    response.assert_status(409);
    let payload: serde_json::Value = response.json();
    assert!(payload["errors"]["threads"].is_array());
    app.assert_database_count("posts", 0).await;
    app.assert_database_count("publications", 0).await;

    // Enable Threads schedule too -> queuing succeeds atomically for both channels.
    save_schedule(&app, workspace, &owner, "threads").await;
    app.post(&batch_url)
        .acting_as(&owner)
        .json(json!({
            "request_key": "queue-both",
            "action": "queue",
            "channels": [
                { "network": "linkedin", "body": "Queued LinkedIn", "expected_delivery_target": "simulated" },
                { "network": "threads", "body": "Queued Threads", "expected_delivery_target": "simulated" }
            ]
        }))
        .await
        .assert_ok();

    app.assert_database_count("posts", 2).await;
    app.assert_database_count("publications", 2).await;
    for network in ["linkedin", "threads"] {
        let post_id = db::table("posts")
            .filter(col("request_key").eq(format!("queue-both:{network}")))
            .value::<uuid::Uuid>("id")
            .await?
            .unwrap();
        let state = db::table("publications")
            .filter(col("post_id").eq(post_id))
            .value::<String>("state")
            .await?
            .unwrap();
        let due_at = db::table("publications")
            .filter(col("post_id").eq(post_id))
            .value::<Option<i64>>("due_at")
            .await?
            .flatten();
        assert_eq!(state, "scheduled");
        assert!(
            due_at.is_some(),
            "expected {network} publication to receive a queue slot"
        );
    }
    Ok(())
}

#[laravel::test]
async fn batch_publish_dispatches_and_delivers_each_selected_channel(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Batch Publish").await?;
    connect_channel(&app, workspace, &owner, "linkedin").await;
    connect_channel(&app, workspace, &owner, "threads").await;

    let long_key = "k".repeat(64);
    let response = app
        .post(format!("/w/{workspace}/publishing/posts/batch"))
        .acting_as(&owner)
        .json(json!({
            "request_key": long_key,
            "action": "publish",
            "channels": [
                { "network": "linkedin", "body": "Live on LinkedIn", "driver": "simulated", "expected_delivery_target": "simulated" },
                { "network": "threads", "body": "Live on Threads", "driver": "simulated", "expected_delivery_target": "simulated" }
            ]
        }))
        .await;
    response.assert_ok();
    let payload: serde_json::Value = response.json();
    let created = payload["posts"].as_array().expect("created posts");
    assert_eq!(created.len(), 2);

    for item in created {
        let id = uuid::Uuid::parse_str(item["id"].as_str().unwrap()).unwrap();
        worker::process(id).await?;
        app.assert_database_has(
            "publications",
            json!({"post_id": id, "state": "published", "external_id": format!("simulated:{id}")}),
        )
        .await;
    }
    Ok(())
}

async fn shared_image(workspace: uuid::Uuid, owner: &User, digest: &str) -> laravel::Result<uuid::Uuid> {
    db::table("media_blobs")
        .insert(values! {
            workspace_id: workspace,
            digest: digest,
            content: vec![0x89_u8, 0x50, 0x4e, 0x47],
            mime: "image/png",
        })
        .await?;
    db::table("media_files")
        .insert(values! {
            workspace_id: workspace,
            user_id: owner.id,
            created_by: owner.id,
            visibility: "workspace",
            digest: digest,
            name: format!("{digest}.png"),
        })
        .await?;
    Ok(db::table("media_files")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("digest").eq(digest))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap())
}

async fn post_images(request_key: &str) -> laravel::Result<Vec<uuid::Uuid>> {
    let post = db::table("posts")
        .filter(col("request_key").eq(request_key))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    db::transaction(async move |tx| {
        tx.query("SELECT media_id FROM post_media WHERE post_id=$1 ORDER BY position")
            .bind(post)
            .select()
            .await?
            .into_iter()
            .map(|row| row.try_get("media_id"))
            .collect()
    })
    .await
}

#[laravel::test]
async fn batch_gives_each_channel_its_own_images_and_rejects_a_channel_over_its_limit(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Batch Images").await?;
    let first = shared_image(workspace, &owner, "first").await?;
    let second = shared_image(workspace, &owner, "second").await?;
    let third = shared_image(workspace, &owner, "third").await?;
    let batch_url = format!("/w/{workspace}/publishing/posts/batch");

    // LinkedIn keeps the shared images; Threads carries only the image chosen for it.
    app.post(&batch_url)
        .acting_as(&owner)
        .json(json!({
            "request_key": "per-channel-images",
            "action": "save",
            "body": "Launch",
            "media_ids": [first, second],
            "channels": [
                { "network": "linkedin" },
                { "network": "threads", "media_ids": [third] }
            ]
        }))
        .await
        .assert_ok();
    assert_eq!(post_images("per-channel-images:linkedin").await?, vec![first, second]);
    assert_eq!(post_images("per-channel-images:threads").await?, vec![third]);

    // A channel may also go without images while the others keep theirs.
    app.post(&batch_url)
        .acting_as(&owner)
        .json(json!({
            "request_key": "text-only-threads",
            "action": "save",
            "body": "Launch",
            "media_ids": [first],
            "channels": [
                { "network": "linkedin" },
                { "network": "threads", "media_ids": [] }
            ]
        }))
        .await
        .assert_ok();
    assert_eq!(post_images("text-only-threads:linkedin").await?, vec![first]);
    assert!(post_images("text-only-threads:threads").await?.is_empty());

    // An image twice in one channel's list, or more images than a channel takes, rejects the whole batch.
    app.post(&batch_url)
        .acting_as(&owner)
        .json(json!({
            "request_key": "repeated-image",
            "action": "save",
            "body": "Launch",
            "channels": [
                { "network": "linkedin", "media_ids": [first] },
                { "network": "threads", "media_ids": [second, second] }
            ]
        }))
        .await
        .assert_status(422);
    let mut many = Vec::new();
    for index in 0..21 {
        many.push(shared_image(workspace, &owner, &format!("many-{index}")).await?);
    }
    let response = app
        .post(&batch_url)
        .acting_as(&owner)
        .json(json!({
            "request_key": "too-many-images",
            "action": "save",
            "body": "Launch",
            "channels": [
                { "network": "linkedin", "media_ids": [first] },
                { "network": "threads", "media_ids": many }
            ]
        }))
        .await;
    response.assert_status(422);
    let errors: serde_json::Value = response.json();
    assert!(errors.to_string().contains("Attach at most 20 images."), "{errors}");
    app.assert_database_count("posts", 4).await;
    Ok(())
}

/// A channel's own images pass the same checks as the shared ones: each must exist in this
/// workspace and be readable to the author, or nothing is written.
#[laravel::test]
async fn batch_rejects_channel_images_the_author_may_not_attach(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Batch Image Denials").await?;
    db::table("workspace_memberships")
        .insert(values! { workspace_id: workspace, user_id: member.id, role: "member" })
        .await?;
    let outsider = User::factory().create().await?;
    let elsewhere = create_workspace(&app, &outsider, "Elsewhere").await?;
    let foreign = shared_image(elsewhere, &outsider, "foreign").await?;
    let private = shared_image(workspace, &owner, "owners-private").await?;
    db::table("media_files")
        .filter(col("id").eq(private))
        .update(values! { visibility: "private" })
        .await?;
    let own = shared_image(workspace, &member, "members-own").await?;
    let batch_url = format!("/w/{workspace}/publishing/posts/batch");

    // A teammate's private image is hidden as if it did not exist; the others read as unavailable.
    for (key, image, status) in [
        ("foreign-image", foreign, 422),
        ("private-image", private, 404),
        ("missing-image", uuid::Uuid::from_u128(0), 422),
    ] {
        let response = app
            .post(&batch_url)
            .acting_as(&member)
            .json(json!({
                "request_key": key,
                "action": "save",
                "body": "Launch",
                "media_ids": [own],
                "channels": [
                    { "network": "linkedin" },
                    { "network": "threads", "media_ids": [image] }
                ]
            }))
            .await;
        response.assert_status(status);
        if status == 422 {
            let errors: serde_json::Value = response.json();
            assert!(errors.to_string().contains("no longer available"), "{key}: {errors}");
        }
    }
    app.assert_database_count("posts", 0).await;
    app.assert_database_count("post_media", 0).await;

    // Shared images that every channel replaced are not attached anywhere, so they are not checked.
    app.post(&batch_url)
        .acting_as(&member)
        .json(json!({
            "request_key": "replaced-shared",
            "action": "save",
            "body": "Launch",
            "media_ids": [foreign],
            "channels": [
                { "network": "linkedin", "media_ids": [own] },
                { "network": "threads", "media_ids": [] }
            ]
        }))
        .await
        .assert_ok();
    assert_eq!(post_images("replaced-shared:linkedin").await?, vec![own]);
    assert!(post_images("replaced-shared:threads").await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn batch_save_allows_over_channel_limit_drafts_while_delivery_enforces_limits(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Permissive Batch Drafts").await?;
    connect_channel(&app, workspace, &owner, "linkedin").await;
    connect_channel(&app, workspace, &owner, "threads").await;
    save_schedule(&app, workspace, &owner, "linkedin").await;
    save_schedule(&app, workspace, &owner, "threads").await;

    let batch_url = format!("/w/{workspace}/publishing/posts/batch");
    let shared_body = "a".repeat(600);

    // 600 chars exceeds Threads (500) but fits LinkedIn (3000) and the shared draft storage ceiling -> save succeeds.
    let response = app
        .post(&batch_url)
        .acting_as(&owner)
        .json(json!({
            "request_key": "over-threads-draft",
            "action": "save",
            "body": shared_body,
            "zone": "UTC",
            "channels": [
                { "network": "linkedin" },
                { "network": "threads" }
            ]
        }))
        .await;
    response.assert_ok();
    app.assert_database_count("posts", 2).await;
    app.assert_database_has(
        "posts",
        json!({
            "workspace_id": workspace,
            "network": "threads",
            "body": shared_body,
            "request_key": "over-threads-draft:threads",
        }),
    )
    .await;

    // Empty text and text above the shared draft storage ceiling are still rejected on save.
    app.post(&batch_url)
        .acting_as(&owner)
        .json(json!({
            "request_key": "empty-draft",
            "action": "save",
            "body": "   ",
            "zone": "UTC",
            "channels": [
                { "network": "linkedin" },
                { "network": "threads" }
            ]
        }))
        .await
        .assert_status(422);
    app.post(&batch_url)
        .acting_as(&owner)
        .json(json!({
            "request_key": "above-storage-ceiling",
            "action": "save",
            "body": "a".repeat(20_001),
            "zone": "UTC",
            "channels": [
                { "network": "linkedin" },
                { "network": "threads" }
            ]
        }))
        .await
        .assert_status(422);

    // Delivery actions (publish, queue, schedule) still reject the 600-char Threads post with 422.
    let due = laravel::now().timestamp().as_second() + 600;
    for (action, extra_due) in [("publish", None), ("queue", None), ("schedule", Some(due))] {
        let mut payload = json!({
            "request_key": format!("deliver-{action}"),
            "action": action,
            "body": shared_body,
            "zone": "UTC",
            "channels": [
                { "network": "linkedin", "driver": "simulated", "expected_delivery_target": "simulated" },
                { "network": "threads", "driver": "simulated", "expected_delivery_target": "simulated" }
            ]
        });
        if let Some(ts) = extra_due {
            payload["due"] = json!(ts);
        }
        let delivery = app.post(&batch_url).acting_as(&owner).json(payload).await;
        delivery.assert_status(422);
        let body: serde_json::Value = delivery.json();
        assert!(
            body["errors"]["threads"].is_array(),
            "expected threads limit error for {action}: {body}"
        );
    }

    app.assert_database_count("posts", 2).await;
    Ok(())
}
