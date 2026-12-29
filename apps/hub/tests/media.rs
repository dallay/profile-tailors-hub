use app::models::User;
use laravel::{
    db::{self, col},
    http::client::Attachment,
    testing::prelude::*,
};

/// A distinct tiny PNG per `name`; uploading identical bytes returns the author's existing file.
fn named_png(name: &str) -> Vec<u8> {
    let seed = name
        .bytes()
        .fold(7u32, |hash, byte| hash.wrapping_mul(31).wrapping_add(byte.into()));
    let [r, g, b, _] = seed.to_le_bytes();
    let mut buffer = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(3, 3, image::Rgb([r, g, b])))
        .write_to(&mut buffer, image::ImageFormat::Png)
        .unwrap();
    buffer.into_inner()
}

fn png() -> Vec<u8> {
    let mut buffer = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(3, 3)
        .write_to(&mut buffer, image::ImageFormat::Png)
        .unwrap();
    buffer.into_inner()
}

#[laravel::test]
async fn an_author_uploading_the_same_image_again_gets_their_existing_file(app: Application) -> laravel::Result<()> {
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
        let mut uploads = Vec::new();
        for file in ["logo.png", "another.png"] {
            let response = app
                .post(&path)
                .acting_as(&user)
                .attach("image", Attachment::from_data(png(), file))
                .await;
            response.assert_ok();
            uploads.push(response.json());
        }
        // The same bytes again return the author's existing file instead of a second entry.
        assert_eq!(uploads[0]["duplicate"], false);
        assert_eq!(uploads[1]["duplicate"], true);
        assert_eq!(uploads[0]["id"], uploads[1]["id"]);
        let files = db::table("media_files").filter(col("workspace_id").eq(workspace));
        assert_eq!(files.clone().count().await?, 1);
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
    app.assert_database_count("media_files", 1).await;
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
        .json(json!({"action":"idea","request_key":"test","body":"Idea","media_ids":[file]}))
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
    let input = json!({"id":id,"revision":revision,"action":"publish","body":"Ready","media_ids":[file],"driver":"simulated","expected_delivery_target":"simulated"});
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
        .attach("image", Attachment::from_data(named_png("newest.png"), "newest.png"))
        .await;
    upload.assert_ok();
    let newest = upload.json()["id"].as_str().expect("upload id").to_owned();
    let hidden = app
        .post(&root)
        .acting_as(&owner)
        .attach(
            "image",
            Attachment::from_data(named_png("owner-private.png"), "owner-private.png"),
        )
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
        .attach("image", Attachment::from_data(named_png("foreign.png"), "foreign.png"))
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
        .json(json!({"action":"save","request_key":"old-media-attachment","body":"Attached image","media_ids":[old]}))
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

#[laravel::test]
async fn a_post_keeps_several_images_in_the_order_they_were_chosen(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&user)
        .json(json!({"name":"Gallery"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Gallery"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let mut images = Vec::new();
    for (index, name) in ["one.png", "two.png", "three.png"].into_iter().enumerate() {
        let mut buffer = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(index as u32 + 1, 1)
            .write_to(&mut buffer, image::ImageFormat::Png)
            .unwrap();
        let response = app
            .post(format!("/w/{workspace}/media"))
            .acting_as(&user)
            .attach("image", Attachment::from_data(buffer.into_inner(), name))
            .await;
        response.assert_ok();
        images.push(serde_json::from_value::<uuid::Uuid>(response.json()["id"].clone())?);
    }
    let posts = format!("/w/{workspace}/publishing/posts");
    let order = [images[2], images[0], images[1]];
    app.post(&posts)
        .acting_as(&user)
        .json(json!({"action":"save","request_key":"gallery","body":"Three photos","media_ids":order}))
        .await
        .assert_ok();
    let post = db::table("posts").filter(col("request_key").eq("gallery"));
    let id = post.clone().value::<uuid::Uuid>("id").await?.unwrap();
    let listed = |page: laravel::testing::TestResponse| {
        page.assert_inertia().prop("posts").expect("posts")[0]["media_ids"].clone()
    };
    let page = app.get(format!("/w/{workspace}/publishing")).acting_as(&user).await;
    assert_eq!(listed(page), json!(order));
    // The first image is also the cover a rollback to the single-image release publishes.
    app.assert_database_has("posts", json!({"id":id,"media_id":images[2]}))
        .await;
    app.post(format!("/w/{workspace}/media/{}/delete", images[0]))
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_status(409);

    let revision = post.value::<u64>("revision").await?.unwrap();
    let reordered = [images[1], images[2]];
    app.post(&posts)
        .acting_as(&user)
        .json(json!({"action":"save","id":id,"revision":revision,"body":"Two photos","media_ids":reordered}))
        .await
        .assert_ok();
    let page = app.get(format!("/w/{workspace}/publishing")).acting_as(&user).await;
    assert_eq!(listed(page), json!(reordered));
    app.assert_database_count("post_media", 2).await;
    // Dropped from the post, the image is free to delete again.
    app.post(format!("/w/{workspace}/media/{}/delete", images[0]))
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_ok();

    for media_ids in [json!([images[1], images[1]]), json!(vec![images[1]; 21])] {
        app.post(&posts)
            .acting_as(&user)
            .json(json!({"action":"save","request_key":"too-many","body":"Rejected","media_ids":media_ids}))
            .await
            .assert_status(422);
    }
    Ok(())
}
