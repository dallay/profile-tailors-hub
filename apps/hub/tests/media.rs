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
