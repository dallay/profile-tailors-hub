use app::models::User;
use laravel::{
    db::{self, col},
    http::client::Attachment,
    testing::prelude::*,
};

fn png() -> Vec<u8> {
    let mut buffer = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(3, 3)
        .write_to(&mut buffer, image::ImageFormat::Png)
        .unwrap();
    buffer.into_inner()
}

#[laravel::test]
async fn deduplication_respects_tenants_and_last_reference(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    for name in ["Alpha", "Beta"] {
        app.post("/workspaces")
            .acting_as(&user)
            .json(json!({"name":name}))
            .await
            .assert_ok();
        let workspace = db::table("workspaces")
            .filter(col("name").eq(name))
            .value::<uuid::Uuid>("id")
            .await?
            .unwrap();
        let path = format!("/w/{workspace}/media");
        for file in ["logo.png", "another.png"] {
            app.post(&path)
                .acting_as(&user)
                .attach("image", Attachment::from_data(png(), file))
                .await
                .assert_ok();
        }
        let files = db::table("media_files").filter(col("workspace_id").eq(workspace));
        assert_eq!(files.clone().count().await?, 2);
        let id = files
            .clone()
            .filter(col("name").eq("logo.png"))
            .value::<uuid::Uuid>("id")
            .await?
            .unwrap();
        app.get(format!("{path}/{id}"))
            .acting_as(&other)
            .await
            .assert_not_found();
        app.get(format!("{path}/{id}"))
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_header("content-type", "image/png")
            .assert_header("referrer-policy", "no-referrer");
        app.post(format!("{path}/{id}/delete"))
            .acting_as(&user)
            .json(json!({}))
            .await
            .assert_ok();
        app.post(&path)
            .acting_as(&user)
            .attach("image", Attachment::from_data(b"invalid".to_vec(), "fake.png"))
            .await
            .assert_status(422);
    }
    app.assert_database_count("media_blobs", 2).await;
    app.assert_database_count("media_files", 2).await;
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Beta"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let file = db::table("media_files")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    app.post(format!("/w/{workspace}/media/{file}/delete"))
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_ok();
    app.assert_database_count("media_blobs", 1).await;
    Ok(())
}

#[laravel::test]
async fn ideas_with_images_can_be_published_to_threads(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&user)
        .json(json!({"name":"Studio"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Studio"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let root = format!("/w/{workspace}");
    app.post(format!("{root}/media"))
        .acting_as(&user)
        .attach("image", Attachment::from_data(png(), "test.png"))
        .await
        .assert_ok();
    let file = db::table("media_files")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let posts = format!("{root}/publishing/posts?network=threads");
    app.post(&posts)
        .acting_as(&user)
        .json(json!({"action":"idea","request_key":"test","body":"Idea","media_id":file}))
        .await
        .assert_ok();
    app.assert_database_has("posts", json!({"idea":true,"network":"threads","media_id":file}))
        .await;
    app.post(format!("{root}/media/{file}/delete"))
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_status(409);
    let post = db::table("posts").filter(col("media_id").eq(file));
    let id = post.clone().value::<uuid::Uuid>("id").await?.unwrap();
    let revision = post.value::<u64>("revision").await?.unwrap();
    for network in ["linkedin", "threads"] {
        app.post(format!("{root}/publishing/connect?network={network}"))
            .acting_as(&user)
            .json(json!({}))
            .await
            .assert_ok();
    }
    app.assert_database_count("social_connections", 2).await;
    app.post(format!("{root}/publishing/disconnect"))
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_ok();
    let input = json!({"id":id,"revision":revision,"action":"publish","body":"Ready","media_id":file,"driver":"simulated","expected_delivery_target":"simulated"});
    app.post(format!("{root}/publishing/posts"))
        .acting_as(&user)
        .json(input.clone())
        .await
        .assert_not_found();
    app.post(&posts).acting_as(&user).json(input).await.assert_ok();
    app.assert_database_has("posts", json!({"id":id,"idea":false,"media_id":file}))
        .await;
    app.assert_database_has("publications", json!({"post_id":id,"state":"published"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn media_collection_paginates_and_keeps_old_selection_scoped(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    for (name, actor) in [("Paginated studio", &owner), ("Other studio", &outsider)] {
        app.post("/workspaces")
            .acting_as(actor)
            .json(json!({"name":name}))
            .await
            .assert_ok();
    }
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Paginated studio"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("workspace");
    let other_workspace = db::table("workspaces")
        .filter(col("name").eq("Other studio"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("other workspace");
    db::table("workspace_memberships")
        .insert(laravel::db::values! {
            workspace_id: workspace, user_id: member.id, role: "member"
        })
        .await?;
    let root = format!("/w/{workspace}/media");
    let upload = app
        .post(&root)
        .acting_as(&owner)
        .attach("image", Attachment::from_data(png(), "newest.png"))
        .await;
    upload.assert_ok();
    let newest = upload.json()["id"].as_str().expect("upload id").to_owned();
    let hidden = app
        .post(&root)
        .acting_as(&owner)
        .attach("image", Attachment::from_data(png(), "owner-private.png"))
        .await;
    hidden.assert_ok();
    let hidden = uuid::Uuid::parse_str(hidden.json()["id"].as_str().expect("private id")).unwrap();
    db::table("media_files")
        .filter(col("id").eq(hidden))
        .update(laravel::db::values! { visibility: "private" })
        .await?;
    let foreign = app
        .post(format!("/w/{other_workspace}/media"))
        .acting_as(&outsider)
        .attach("image", Attachment::from_data(png(), "foreign.png"))
        .await;
    foreign.assert_ok();
    let foreign = foreign.json()["id"].as_str().expect("foreign id").to_owned();
    // All 105 ids encode the same UUIDv7 millisecond. Their complete UUID, not just its time,
    // orders the page. The files share the real image blob in the same tenant.
    db::transaction(async |tx| {
        tx.query(
            "INSERT INTO media_files(id,workspace_id,user_id,digest,name,created_by,updated_by,visibility)
            SELECT ('01900000-0000-7000-8000-' || lpad(g::text,12,'0'))::uuid, f.workspace_id,f.user_id,
                    f.digest,'asset-' || lpad(g::text,3,'0') || '.png',f.created_by,f.updated_by,'workspace'
            FROM media_files f CROSS JOIN generate_series(1,105) g WHERE f.workspace_id=$1 AND f.name='newest.png'",
        )
        .bind(workspace)
        .statement()
        .await?;
        Ok(())
    })
    .await?;

    let old = "01900000-0000-7000-8000-000000000001";
    app.post(format!("/w/{workspace}/publishing/posts"))
        .acting_as(&owner)
        .json(json!({"action":"save","request_key":"old-media-attachment","body":"Attached image","media_id":old}))
        .await
        .assert_ok();
    let post = db::table("posts")
        .filter(col("request_key").eq("old-media-attachment"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("attached draft");
    // Even a direct legacy writer cannot introduce a cross-tenant attachment. The validated
    // composite FK makes the global media id probe safe, and the original attachment stays in use.
    let foreign_id = uuid::Uuid::parse_str(&foreign).unwrap();
    let violation: laravel::Result<()> = db::transaction(async |tx| {
        tx.query("UPDATE posts SET media_id=$1 WHERE id=$2")
            .bind(foreign_id)
            .bind(post)
            .statement()
            .await?;
        Ok(())
    })
    .await;
    let violation = violation.expect_err("cross-workspace FK must reject the direct update");
    assert!(
        violation.to_string().contains("posts_media_fkey"),
        "unexpected constraint error: {violation}"
    );
    app.assert_database_has("posts", json!({"id":post,"media_id":old}))
        .await;
    app.post(format!("{root}/{old}/delete"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_status(409);
    let mut cursor: Option<String> = None;
    let mut seen = Vec::new();
    for size in [50, 50, 6] {
        let path = format!(
            "{root}?selected={old}{}",
            cursor.as_ref().map(|id| format!("&after={id}")).unwrap_or_default()
        );
        let response = app.get(path).acting_as(&member).await;
        response.assert_ok().assert_header("cache-control", "private, no-store");
        let data = response.json();
        assert_eq!(data["selected"]["id"], old);
        assert_eq!(data["selected"]["name"], "asset-001.png");
        assert_eq!(data["selected"]["mine"], false);
        assert_eq!(data["selected"]["can_delete"], false);
        assert_eq!(data["selected"]["attached"], true);
        let files = data["files"].as_array().expect("page of files");
        assert_eq!(files.len(), size);
        for file in files {
            let id = file["id"].as_str().expect("file id");
            assert_eq!(file["attached"].as_bool(), Some(id == old));
            seen.push(id.to_owned());
        }
        cursor = data["next_cursor"].as_str().map(str::to_owned);
        assert_eq!(
            cursor.as_deref(),
            if size == 50 {
                seen.last().map(String::as_str)
            } else {
                None
            }
        );
    }
    let expected: Vec<_> = std::iter::once(newest)
        .chain((1..=105).rev().map(|g| format!("01900000-0000-7000-8000-{g:012}")))
        .collect();
    assert_eq!(seen, expected, "stable cursor, no duplicates or hidden files");

    for denied in [hidden.to_string(), foreign.clone()] {
        let response = app
            .get(format!("{root}?selected={denied}&after={foreign}"))
            .acting_as(&member)
            .await;
        response.assert_ok();
        let data = response.json();
        assert!(data["selected"].is_null());
        assert!(
            data["files"]
                .as_array()
                .unwrap()
                .iter()
                .all(|file| file["id"] != denied)
        );
    }
    let fixed = app.get(format!("{root}?limit=99999")).acting_as(&member).await;
    fixed.assert_ok();
    assert_eq!(fixed.json()["files"].as_array().expect("bounded page").len(), 50);
    app.get(format!("{root}?after=00000000-0000-0000-0000-000000000000"))
        .acting_as(&member)
        .await
        .assert_status(422);
    app.get(format!("{root}?after=not-a-uuid"))
        .acting_as(&member)
        .await
        .assert_status(422);
    app.get(format!("{root}?selected=not-a-uuid"))
        .acting_as(&member)
        .await
        .assert_status(422);
    app.get(format!("{root}?selected={old}"))
        .acting_as(&outsider)
        .await
        .assert_not_found();
    let page = app.get(format!("/w/{workspace}/publishing")).acting_as(&member).await;
    assert!(
        page.assert_inertia().prop("media").is_none(),
        "the editor must not preload the library"
    );
    Ok(())
}
