//! Social access rules for private rows: a legacy private row stays with its author, owners
//! included, and every path answers 404 outside that boundary.

mod support;

use app::{models::User, publishing::worker};
use laravel::{
    db::{self, col, values},
    http::client::Attachment,
    testing::prelude::*,
};
use support::create_workspace;

/// A tiny PNG whose pixels come from `name`, so each named upload is a distinct image: the library
/// returns an author's existing file when they upload the same bytes again.
fn png(name: &str) -> Vec<u8> {
    let seed = name
        .bytes()
        .fold(7u32, |hash, byte| hash.wrapping_mul(31).wrapping_add(byte.into()));
    let [r, g, b, _] = seed.to_le_bytes();
    let mut buffer = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(2, 2, image::Rgb([r, g, b])))
        .write_to(&mut buffer, image::ImageFormat::Png)
        .unwrap();
    buffer.into_inner()
}

async fn add_member(workspace: uuid::Uuid, user: &User) -> laravel::Result<()> {
    db::table("workspace_memberships")
        .insert(values! { workspace_id: workspace, user_id: user.id, role: "member" })
        .await?;
    Ok(())
}

/// Saves a LinkedIn draft and uploads an image as `user`, returning the post, its revision and
/// the image.
async fn draft_with_image(
    app: &Application,
    user: &User,
    workspace: uuid::Uuid,
    key: &str,
) -> laravel::Result<(uuid::Uuid, i64, uuid::Uuid)> {
    app.post(format!("/w/{workspace}/publishing/posts"))
        .acting_as(user)
        .json(json!({"request_key":key,"action":"save","body":format!("Draft {key}")}))
        .await
        .assert_ok();
    let post = db::table("posts").filter(col("request_key").eq(key));
    let id = post.clone().value::<uuid::Uuid>("id").await?.expect("post");
    let revision = post.value::<i64>("revision").await?.expect("revision");
    app.post(format!("/w/{workspace}/media"))
        .acting_as(user)
        .attach("image", Attachment::from_data(png(key), format!("{key}.png")))
        .await
        .assert_ok();
    let image = db::table("media_files")
        .filter(col("name").eq(format!("{key}.png")))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("image");
    Ok((id, revision, image))
}

/// Turns a post and an image back into private rows, as every row written before step 3 is.
async fn make_private(post: uuid::Uuid, image: uuid::Uuid) -> laravel::Result<()> {
    db::table("posts")
        .filter(col("id").eq(post))
        .update(values! { visibility: "private" })
        .await?;
    db::table("media_files")
        .filter(col("id").eq(image))
        .update(values! { visibility: "private" })
        .await?;
    Ok(())
}

#[laravel::test]
async fn private_social_rows_stay_with_their_author_even_for_owners(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Private social rows").await?;
    add_member(workspace, &member).await?;
    let (post, revision, image) = draft_with_image(&app, &member, workspace, "member-draft").await?;
    let (owner_post, _, owner_image) = draft_with_image(&app, &owner, workspace, "owner-draft").await?;
    make_private(post, image).await?;
    make_private(owner_post, owner_image).await?;
    let root = format!("/w/{workspace}");

    // Each author sees only their own post and image.
    for user in [&owner, &member] {
        app.get(format!("{root}/publishing"))
            .acting_as(user)
            .await
            .assert_inertia()
            .has_count("posts", 1);
        let response = app.get(format!("{root}/media")).acting_as(user).await;
        response.assert_ok();
        assert_eq!(response.json()["files"].as_array().expect("media page").len(), 1);
    }
    let edit = json!({"action":"save","id":post,"revision":revision,"body":"Taken over"});
    app.post(format!("{root}/publishing/posts"))
        .acting_as(&owner)
        .json(edit.clone())
        .await
        .assert_not_found();
    for path in [format!("{root}/media/{image}"), format!("{root}/media/{owner_image}")] {
        let stranger = if path.ends_with(&image.to_string()) {
            &owner
        } else {
            &member
        };
        app.get(&path).acting_as(stranger).await.assert_not_found();
        app.post(format!("{path}/delete"))
            .acting_as(stranger)
            .json(json!({}))
            .await
            .assert_not_found();
    }
    // Attaching someone else's image to your own post is refused the same way.
    app.post(format!("{root}/publishing/posts"))
        .acting_as(&owner)
        .json(json!({"request_key":"owner-steals-image","action":"save","body":"Mine","media_ids":[image]}))
        .await
        .assert_not_found();

    app.assert_database_has(
        "posts",
        json!({"id":post,"body":"Draft member-draft","revision":revision}),
    )
    .await;
    app.assert_database_count("media_files", 2).await;
    app.get(format!("{root}/media/{image}"))
        .acting_as(&member)
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn tampered_social_ids_answer_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let first = create_workspace(&app, &user, "First social workspace").await?;
    let second = create_workspace(&app, &user, "Second social workspace").await?;
    let (post, revision, image) = draft_with_image(&app, &user, first, "first-draft").await?;
    let edit = json!({"action":"save","id":post,"revision":revision,"body":"Moved"});

    // The same post under another network, another workspace, or with an unknown id.
    app.post(format!("/w/{first}/publishing/posts?network=threads"))
        .acting_as(&user)
        .json(edit.clone())
        .await
        .assert_not_found();
    app.post(format!("/w/{second}/publishing/posts"))
        .acting_as(&user)
        .json(edit)
        .await
        .assert_not_found();
    app.post(format!("/w/{first}/publishing/posts"))
        .acting_as(&user)
        .json(json!({"action":"save","id":uuid::Uuid::from_u128(42),"revision":1,"body":"Unknown"}))
        .await
        .assert_not_found();
    // An image is only reachable in the workspace it was uploaded to.
    app.get(format!("/w/{second}/media/{image}"))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.post(format!("/w/{second}/publishing/posts"))
        .acting_as(&user)
        .json(json!({"request_key":"second-draft","action":"save","body":"Second","media_ids":[image]}))
        .await
        .assert_not_found();
    app.assert_database_has("posts", json!({"id":post,"body":"Draft first-draft"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn a_removed_member_reaches_no_social_path(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Removed member").await?;
    add_member(workspace, &member).await?;
    let (_, _, image) = draft_with_image(&app, &member, workspace, "removed-draft").await?;
    db::table("workspace_memberships")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("user_id").eq(member.id))
        .delete()
        .await?;

    let root = format!("/w/{workspace}");
    app.get(format!("{root}/publishing"))
        .acting_as(&member)
        .await
        .assert_not_found();
    for (path, body) in [
        (
            "publishing/posts",
            json!({"request_key":"after-removal","action":"save","body":"Late"}),
        ),
        ("publishing/connect", json!({})),
        ("publishing/disconnect", json!({})),
    ] {
        app.post(format!("{root}/{path}"))
            .acting_as(&member)
            .json(body)
            .await
            .assert_not_found();
    }
    app.post(format!("{root}/publishing/schedule"))
        .acting_as(&member)
        .header("X-Inertia", "true")
        .form([("time_zone", "UTC"), ("enabled", "true")])
        .await
        .assert_not_found();
    app.get(format!("{root}/media?selected={image}"))
        .acting_as(&member)
        .await
        .assert_not_found();
    app.post(format!("{root}/media"))
        .acting_as(&member)
        .attach("image", Attachment::from_data(png("late.png"), "late.png"))
        .await
        .assert_not_found();
    app.get(format!("{root}/media/{image}"))
        .acting_as(&member)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn the_worker_sends_nothing_once_the_workspace_is_archived(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Closed before delivery").await?;
    let root = format!("/w/{workspace}/publishing");
    app.post(format!("{root}/connect"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(format!("{root}/posts"))
        .acting_as(&owner)
        .json(json!({
            "request_key":"due-soon","action":"schedule","body":"Due soon",
            "due":laravel::now().timestamp().as_second() + 60,"zone":"UTC",
            "driver":"simulated","expected_delivery_target":"simulated"
        }))
        .await
        .assert_ok();
    let post = db::table("posts")
        .filter(col("request_key").eq("due-soon"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("post");
    // Archived between scheduling and the claim.
    db::table("workspaces")
        .filter(col("id").eq(workspace))
        .update(values! { archived_at: laravel::now().timestamp().as_second() })
        .await?;
    app.get(format!("/w/{workspace}/media"))
        .acting_as(&owner)
        .await
        .assert_not_found();
    app.travel(2.minutes());
    worker::process(post).await?;
    app.assert_database_count("publication_attempts", 0).await;
    app.assert_database_has("publications", json!({"post_id":post,"state":"cancelled"}))
        .await;
    Ok(())
}

/// The archive trigger cancels scheduled posts, so the claim normally finds nothing to send. Put
/// the publication back to `scheduled` (as a concurrent writer racing the archive could) so the
/// claim's own access check is what stops the delivery.
#[laravel::test]
async fn the_worker_access_check_refuses_a_due_post_in_an_archived_workspace(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Archived with a due post").await?;
    let root = format!("/w/{workspace}/publishing");
    app.post(format!("{root}/connect"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(format!("{root}/posts"))
        .acting_as(&owner)
        .json(json!({
            "request_key":"due-after-archive","action":"schedule","body":"Due after archive",
            "due":laravel::now().timestamp().as_second() + 60,"zone":"UTC",
            "driver":"simulated","expected_delivery_target":"simulated"
        }))
        .await
        .assert_ok();
    let post = db::table("posts")
        .filter(col("request_key").eq("due-after-archive"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("post");
    db::table("workspaces")
        .filter(col("id").eq(workspace))
        .update(values! { archived_at: laravel::now().timestamp().as_second() })
        .await?;
    db::table("publications")
        .filter(col("post_id").eq(post))
        .update(values! { state: "scheduled" })
        .await?;
    app.travel(2.minutes());
    worker::process(post).await?;
    app.assert_database_count("publication_attempts", 0).await;
    // Refused before any provider call, and never left to be claimed again.
    app.assert_database_has(
        "publications",
        json!({"post_id":post,"state":"failed","error":"access_revoked","attempts":0}),
    )
    .await;
    Ok(())
}
