mod support;

use app::{models::User, publishing::worker};
use laravel::{
    db::{self, values},
    testing::prelude::*,
};
use support::create_workspace;

async fn deliver_workspace(workspace: uuid::Uuid) -> laravel::Result<()> {
    let ids: Vec<uuid::Uuid> = db::transaction(async move |tx| {
        let rows = tx
            .query("SELECT id FROM posts WHERE workspace_id=$1 ORDER BY id")
            .bind(workspace)
            .select()
            .await?;
        rows.into_iter().map(|r| r.try_get("id")).collect()
    })
    .await?;
    for id in ids {
        worker::process(id).await?;
    }
    Ok(())
}

async fn connect_channel(app: &Application, workspace: uuid::Uuid, user: &User, network: &str) {
    app.post(format!("/w/{workspace}/publishing/connect?network={network}"))
        .acting_as(user)
        .json(json!({}))
        .await
        .assert_ok();
}

async fn insert_media(
    workspace: uuid::Uuid,
    user_id: uuid::Uuid,
    digest: &str,
    name: &str,
) -> laravel::Result<uuid::Uuid> {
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
            user_id: user_id,
            created_by: user_id,
            visibility: "workspace",
            digest: digest,
            name: name,
        })
        .await?;
    let media_id: uuid::Uuid = db::transaction(async move |tx| {
        tx.query("SELECT id FROM media_files WHERE workspace_id=$1 AND name=$2 ORDER BY id DESC LIMIT 1")
            .bind(workspace)
            .bind(name)
            .scalar()
            .await?
            .ok_or_else(|| laravel::abort(500))
    })
    .await?;
    Ok(media_id)
}

#[laravel::test]
async fn threads_draft_persists_ordered_items_syncs_item_zero_and_protects_item_media(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Threads Chain").await?;
    connect_channel(&app, workspace, &owner, "threads").await;

    let img0 = insert_media(workspace, owner.id, "th-img-0", "root.png").await?;
    let img1 = insert_media(workspace, owner.id, "th-img-1", "reply.png").await?;

    // Create a 3-item Threads draft with media on item 0 and item 1.
    app.post(format!("/w/{workspace}/publishing/posts?network=threads"))
        .acting_as(&owner)
        .json(json!({
            "action": "save",
            "request_key": "draft-1",
            "thread_items": [
                { "body": "Root post", "media_ids": [img0] },
                { "body": "Reply 1", "media_ids": [img1] },
                { "body": "Reply 2", "media_ids": [] }
            ]
        }))
        .await
        .assert_ok();

    // Verify item 0 stays synchronized with posts.body, posts.media_id, and post_media.
    let (post_id, root_body, root_media_id): (uuid::Uuid, String, Option<uuid::Uuid>) =
        db::transaction(async move |tx| {
            let row = tx
                .query("SELECT id, body, media_id FROM posts WHERE workspace_id=$1 ORDER BY id DESC LIMIT 1")
                .bind(workspace)
                .select_one()
                .await?
                .ok_or_else(|| laravel::abort(500))?;
            Ok((row.try_get("id")?, row.try_get("body")?, row.try_get("media_id")?))
        })
        .await?;
    assert_eq!(root_body, "Root post");
    assert_eq!(root_media_id, Some(img0));

    let post_media_ids: Vec<uuid::Uuid> = db::transaction(async move |tx| {
        let rows = tx
            .query("SELECT media_id FROM post_media WHERE post_id=$1 ORDER BY position")
            .bind(post_id)
            .select()
            .await?;
        rows.into_iter().map(|r| r.try_get("media_id")).collect()
    })
    .await?;
    assert_eq!(post_media_ids, vec![img0]);

    // Deleting media attached only to reply item 1 must be rejected while attached (409).
    app.post(format!("/w/{workspace}/media/{img1}/delete"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_status(409);

    // Listing exposes thread_items in order with per-item media.
    let page = app
        .get(format!("/w/{workspace}/publishing?network=threads"))
        .acting_as(&owner)
        .await;
    let inertia = page.assert_inertia();
    let posts = inertia.prop("posts").expect("posts prop").as_array().unwrap();
    assert_eq!(posts.len(), 1);
    let items = posts[0]["thread_items"].as_array().expect("thread_items array");
    assert_eq!(items.len(), 3);
    assert_eq!(items[0]["position"], json!(0));
    assert_eq!(items[0]["body"], json!("Root post"));
    assert_eq!(items[0]["media_ids"], json!([img0]));
    assert_eq!(items[1]["position"], json!(1));
    assert_eq!(items[1]["body"], json!("Reply 1"));
    assert_eq!(items[1]["media_ids"], json!([img1]));
    assert_eq!(items[2]["position"], json!(2));
    assert_eq!(items[2]["body"], json!("Reply 2"));
    assert_eq!(items[2]["media_ids"], json!([]));

    // Channels metadata exposes maxThreadItems=20 and supportsReplies=true for connected Threads.
    let channels = inertia.prop("channels").expect("channels prop");
    assert_eq!(channels["threads"]["capabilities"]["maxThreadItems"], json!(20));
    assert_eq!(channels["threads"]["supportsReplies"], json!(true));
    assert_eq!(channels["linkedin"]["capabilities"]["maxThreadItems"], json!(1));
    Ok(())
}

#[laravel::test]
async fn threads_validation_rejects_empty_over_limit_over_20_and_linkedin_multi_item(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Threads Validation").await?;
    connect_channel(&app, workspace, &owner, "threads").await;
    connect_channel(&app, workspace, &owner, "linkedin").await;

    // 1. Empty item rejected with 422.
    app.post(format!("/w/{workspace}/publishing/posts?network=threads"))
        .acting_as(&owner)
        .json(json!({
            "action": "save",
            "request_key": "val-1",
            "thread_items": [
                { "body": "Valid root", "media_ids": [] },
                { "body": "   ", "media_ids": [] }
            ]
        }))
        .await
        .assert_status(422);

    // 2. Item exceeding 500 Unicode scalar values can be saved as a draft, but is rejected with 422 on delivery.
    let over_limit = "a".repeat(501);
    app.post(format!("/w/{workspace}/publishing/posts?network=threads"))
        .acting_as(&owner)
        .json(json!({
            "action": "save",
            "request_key": "val-2-draft",
            "thread_items": [
                { "body": "Valid root", "media_ids": [] },
                { "body": over_limit, "media_ids": [] }
            ]
        }))
        .await
        .assert_ok();

    app.post(format!("/w/{workspace}/publishing/posts?network=threads"))
        .acting_as(&owner)
        .json(json!({
            "action": "publish",
            "request_key": "val-2",
            "driver": "simulated",
            "expected_delivery_target": "simulated",
            "thread_items": [
                { "body": "Valid root", "media_ids": [] },
                { "body": over_limit, "media_ids": [] }
            ]
        }))
        .await
        .assert_status(422);

    // 3. 21 items rejected with 422; 20 items accepted.
    let twenty_one: Vec<_> = (0..21)
        .map(|i| json!({ "body": format!("Item {i}"), "media_ids": [] }))
        .collect();
    app.post(format!("/w/{workspace}/publishing/posts?network=threads"))
        .acting_as(&owner)
        .json(json!({
            "action": "save",
            "request_key": "val-3",
            "thread_items": twenty_one
        }))
        .await
        .assert_status(422);

    let twenty: Vec<_> = (0..20)
        .map(|i| json!({ "body": format!("Item {i}"), "media_ids": [] }))
        .collect();
    app.post(format!("/w/{workspace}/publishing/posts?network=threads"))
        .acting_as(&owner)
        .json(json!({
            "action": "save",
            "request_key": "val-4",
            "thread_items": twenty
        }))
        .await
        .assert_ok();

    // 4. LinkedIn multi-item rejected with 422.
    app.post(format!("/w/{workspace}/publishing/posts?network=linkedin"))
        .acting_as(&owner)
        .json(json!({
            "action": "save",
            "request_key": "val-5",
            "thread_items": [
                { "body": "Post 1", "media_ids": [] },
                { "body": "Post 2", "media_ids": [] }
            ]
        }))
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn threads_account_without_manage_replies_scope_blocks_multi_item_publish_but_allows_single_post(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Legacy Scope").await?;
    connect_channel(&app, workspace, &owner, "threads").await;

    // Simulate a legacy Threads connection that only has threads_basic,threads_content_publish.
    db::transaction(async move |tx| {
        tx.query(
            "UPDATE social_accounts SET scopes='threads_basic,threads_content_publish'
             WHERE workspace_id=$1 AND provider='threads'",
        )
        .bind(workspace)
        .statement()
        .await?;
        Ok(())
    })
    .await?;

    // Index reports supportsReplies=false.
    let page = app
        .get(format!("/w/{workspace}/publishing?network=threads"))
        .acting_as(&owner)
        .await;
    let inertia = page.assert_inertia();
    assert_eq!(
        inertia.prop("channels").unwrap()["threads"]["supportsReplies"],
        json!(false)
    );

    // Multi-item publish is blocked (422) until reconnected.
    app.post(format!("/w/{workspace}/publishing/posts?network=threads"))
        .acting_as(&owner)
        .json(json!({
            "action": "publish",
            "request_key": "scope-1",
            "driver": "simulated",
            "expected_delivery_target": "simulated",
            "thread_items": [
                { "body": "Root", "media_ids": [] },
                { "body": "Reply", "media_ids": [] }
            ]
        }))
        .await
        .assert_status(422);

    // Single-post publish still succeeds on the legacy connection.
    app.post(format!("/w/{workspace}/publishing/posts?network=threads"))
        .acting_as(&owner)
        .json(json!({
            "action": "publish",
            "request_key": "scope-2",
            "driver": "simulated",
            "expected_delivery_target": "simulated",
            "body": "Single post still works"
        }))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn simulated_threads_chain_publishes_all_items_and_records_per_item_external_ids(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Simulated Chain").await?;
    connect_channel(&app, workspace, &owner, "threads").await;

    app.post(format!("/w/{workspace}/publishing/posts?network=threads"))
        .acting_as(&owner)
        .json(json!({
            "action": "publish",
            "request_key": "sim-chain-1",
            "driver": "simulated",
            "expected_delivery_target": "simulated",
            "thread_items": [
                { "body": "Part 1", "media_ids": [] },
                { "body": "Part 2", "media_ids": [] },
                { "body": "Part 3", "media_ids": [] }
            ]
        }))
        .await
        .assert_ok();

    deliver_workspace(workspace).await?;

    type ThreadItemRow = (i16, String, Option<String>);
    let (post_state, post_ext, items): (String, Option<String>, Vec<ThreadItemRow>) =
        db::transaction(async move |tx| {
            let post = tx
                .query(
                    "SELECT p.id, d.state, d.external_id FROM posts p
                     JOIN publications d ON d.post_id=p.id
                     WHERE p.workspace_id=$1 ORDER BY p.id DESC LIMIT 1",
                )
                .bind(workspace)
                .select_one()
                .await?
                .ok_or_else(|| laravel::abort(500))?;
            let post_id: uuid::Uuid = post.try_get("id")?;
            let rows = tx
                .query("SELECT position, state, external_id FROM post_thread_items WHERE post_id=$1 ORDER BY position")
                .bind(post_id)
                .select()
                .await?;
            let mut items = Vec::new();
            for r in rows {
                items.push((r.try_get("position")?, r.try_get("state")?, r.try_get("external_id")?));
            }
            Ok((post.try_get("state")?, post.try_get("external_id")?, items))
        })
        .await?;

    assert_eq!(post_state, "published");
    assert!(post_ext.is_some());
    assert_eq!(items.len(), 3);
    for (idx, (pos, state, ext)) in items.iter().enumerate() {
        assert_eq!(*pos, idx as i16);
        assert_eq!(state, "published");
        assert!(ext.is_some(), "item {idx} missing external_id");
    }
    assert_eq!(items[0].2, post_ext);
    Ok(())
}

#[laravel::test]
async fn batch_create_supports_multi_item_threads_alongside_single_item_linkedin(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Multi Channel Thread").await?;
    connect_channel(&app, workspace, &owner, "linkedin").await;
    connect_channel(&app, workspace, &owner, "threads").await;

    app.post(format!("/w/{workspace}/publishing/posts/batch"))
        .acting_as(&owner)
        .json(json!({
            "action": "publish",
            "request_key": "batch-thread-1",
            "body": "Shared fallback",
            "channels": [
                {
                    "network": "linkedin",
                    "driver": "simulated",
                    "expected_delivery_target": "simulated",
                    "body": "Long form LinkedIn post"
                },
                {
                    "network": "threads",
                    "driver": "simulated",
                    "expected_delivery_target": "simulated",
                    "thread_items": [
                        { "body": "Thread hook", "media_ids": [] },
                        { "body": "Thread details", "media_ids": [] }
                    ]
                }
            ]
        }))
        .await
        .assert_ok();

    deliver_workspace(workspace).await?;

    let counts: (i64, i64) = db::transaction(async move |tx| {
        let published_posts: i64 = tx
            .query("SELECT count(*) FROM publications WHERE workspace_id=$1 AND state IN ('published','mocked')")
            .bind(workspace)
            .scalar()
            .await?
            .unwrap_or(0);
        let published_items: i64 = tx
            .query("SELECT count(*) FROM post_thread_items WHERE workspace_id=$1 AND state IN ('published','mocked')")
            .bind(workspace)
            .scalar()
            .await?
            .unwrap_or(0);
        Ok((published_posts, published_items))
    })
    .await?;

    assert_eq!(counts, (2, 2));
    Ok(())
}

#[laravel::test]
async fn worker_resumes_mid_thread_from_published_checkpoint_without_republishing_item_zero(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Resume Checkpoint").await?;
    connect_channel(&app, workspace, &owner, "threads").await;

    app.post(format!("/w/{workspace}/publishing/posts?network=threads"))
        .acting_as(&owner)
        .json(json!({
            "action": "publish",
            "request_key": "resume-1",
            "driver": "simulated",
            "expected_delivery_target": "simulated",
            "thread_items": [
                { "body": "Already published root", "media_ids": [] },
                { "body": "Resumed reply 1", "media_ids": [] },
                { "body": "Resumed reply 2", "media_ids": [] }
            ]
        }))
        .await
        .assert_ok();

    // Simulate a previous attempt that published item 0 and checkpointed its external_id before stopping.
    let post_id: uuid::Uuid = db::transaction(async move |tx| {
        let id: uuid::Uuid = tx
            .query("SELECT id FROM posts WHERE workspace_id=$1 ORDER BY id DESC LIMIT 1")
            .bind(workspace)
            .scalar()
            .await?
            .ok_or_else(|| laravel::abort(500))?;
        tx.query(
            "UPDATE post_thread_items SET state='published', external_id='checkpoint-root-0', published_at=1700000000
             WHERE post_id=$1 AND position=0",
        )
        .bind(id)
        .statement()
        .await?;
        Ok(id)
    })
    .await?;

    worker::process(post_id).await?;

    let items: Vec<(i16, String, Option<String>)> = db::transaction(async move |tx| {
        let rows = tx
            .query("SELECT position, state, external_id FROM post_thread_items WHERE post_id=$1 ORDER BY position")
            .bind(post_id)
            .select()
            .await?;
        rows.into_iter()
            .map(|r| Ok((r.try_get("position")?, r.try_get("state")?, r.try_get("external_id")?)))
            .collect()
    })
    .await?;

    assert_eq!(items.len(), 3);
    // Item 0 MUST keep its original checkpoint external_id (was NOT republished).
    assert_eq!(items[0].1, "published");
    assert_eq!(items[0].2.as_deref(), Some("checkpoint-root-0"));
    // Items 1 and 2 were delivered and marked published.
    assert_eq!(items[1].1, "published");
    assert!(items[1].2.is_some());
    assert_eq!(items[2].1, "published");
    assert!(items[2].2.is_some());
    Ok(())
}
