//! Step 3 of `docs/architecture/social-ownership-and-accounts.md`: new posts and images are shared
//! with the workspace. Members read and edit them; deleting someone else's row and cancelling
//! someone else's scheduled post is for owners; only the author sends a post, through their own
//! connection. Removing a member keeps their shared drafts and drops their private rows.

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

/// A workspace with an owner and two members.
struct Team {
    workspace: uuid::Uuid,
    owner: User,
    member: User,
    colleague: User,
}

async fn team(app: &Application, name: &str) -> laravel::Result<Team> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let colleague = User::factory().create().await?;
    let workspace = create_workspace(app, &owner, name).await?;
    add_member(workspace, &member).await?;
    add_member(workspace, &colleague).await?;
    Ok(Team {
        workspace,
        owner,
        member,
        colleague,
    })
}

fn posts(workspace: uuid::Uuid) -> String {
    format!("/w/{workspace}/publishing/posts")
}

/// Saves a LinkedIn draft as `user` and returns its id and revision.
async fn draft(app: &Application, user: &User, workspace: uuid::Uuid, key: &str) -> laravel::Result<(uuid::Uuid, i64)> {
    app.post(posts(workspace))
        .acting_as(user)
        .json(json!({"request_key":key,"action":"save","body":format!("Draft {key}")}))
        .await
        .assert_ok();
    revision_of(key).await
}

async fn revision_of(key: &str) -> laravel::Result<(uuid::Uuid, i64)> {
    let post = db::table("posts").filter(col("request_key").eq(key));
    let id = post.clone().value::<uuid::Uuid>("id").await?.expect("post");
    let revision = post.value::<i64>("revision").await?.expect("revision");
    Ok((id, revision))
}

async fn current_revision(id: uuid::Uuid) -> laravel::Result<i64> {
    Ok(db::table("posts")
        .filter(col("id").eq(id))
        .value::<i64>("revision")
        .await?
        .expect("revision"))
}

async fn upload(app: &Application, user: &User, workspace: uuid::Uuid, name: &str) -> laravel::Result<uuid::Uuid> {
    app.post(format!("/w/{workspace}/media"))
        .acting_as(user)
        .attach("image", Attachment::from_data(png(name), name.to_owned()))
        .await
        .assert_ok();
    Ok(db::table("media_files")
        .filter(col("name").eq(name))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("image"))
}

async fn connect(app: &Application, user: &User, workspace: uuid::Uuid) {
    app.post(format!("/w/{workspace}/publishing/connect"))
        .acting_as(user)
        .json(json!({}))
        .await
        .assert_ok();
}

/// Schedules `user`'s post a minute ahead through the simulated driver.
fn schedule(id: uuid::Uuid, revision: i64) -> serde_json::Value {
    json!({
        "action":"schedule","id":id,"revision":revision,"body":"Scheduled",
        "due":laravel::now().timestamp().as_second() + 60,"zone":"UTC",
        "driver":"simulated","expected_delivery_target":"simulated"
    })
}

async fn make_private(table: &'static str, id: uuid::Uuid) -> laravel::Result<()> {
    db::table(table)
        .filter(col("id").eq(id))
        .update(values! { visibility: "private" })
        .await?;
    Ok(())
}

#[laravel::test]
async fn every_member_sees_and_edits_a_shared_draft_and_other_workspaces_get_404(
    app: Application,
) -> laravel::Result<()> {
    let team = team(&app, "Shared drafts").await?;
    let stranger = User::factory().create().await?;
    let elsewhere = create_workspace(&app, &stranger, "Somewhere else").await?;
    let (post, revision) = draft(&app, &team.member, team.workspace, "shared-draft").await?;

    for user in [&team.owner, &team.member, &team.colleague] {
        let page = app
            .get(format!("/w/{}/publishing", team.workspace))
            .acting_as(user)
            .await;
        let inertia = page.assert_inertia();
        inertia.has_count("posts", 1);
        let entry = &inertia.prop("posts").expect("posts")[0];
        assert_eq!(entry["visibility"], "workspace");
        assert_eq!(entry["author"], team.member.name.as_str());
        assert_eq!(entry["mine"], user.id == team.member.id);
        assert!(entry.get("created_by").is_none(), "the author id is not sent");
    }

    // Any member edits it; the editor is recorded, the author is kept.
    app.post(posts(team.workspace))
        .acting_as(&team.colleague)
        .json(json!({"action":"save","id":post,"revision":revision,"body":"Improved by a colleague"}))
        .await
        .assert_ok();
    app.assert_database_has(
        "posts",
        json!({"id":post,"body":"Improved by a colleague","created_by":team.member.id,"updated_by":team.colleague.id}),
    )
    .await;

    // Another workspace cannot reach it, by page or by id.
    app.get(format!("/w/{}/publishing", team.workspace))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.get(format!("/w/{elsewhere}/publishing"))
        .acting_as(&stranger)
        .await
        .assert_inertia()
        .has_count("posts", 0);
    let revision = current_revision(post).await?;
    for workspace in [team.workspace, elsewhere] {
        app.post(posts(workspace))
            .acting_as(&stranger)
            .json(json!({"action":"save","id":post,"revision":revision,"body":"Taken"}))
            .await
            .assert_not_found();
    }
    Ok(())
}

#[laravel::test]
async fn two_members_editing_the_same_revision_conflict(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Concurrent editors").await?;
    let (post, revision) = draft(&app, &team.member, team.workspace, "contended").await?;
    app.post(posts(team.workspace))
        .acting_as(&team.owner)
        .json(json!({"action":"save","id":post,"revision":revision,"body":"First"}))
        .await
        .assert_ok();
    app.post(posts(team.workspace))
        .acting_as(&team.member)
        .json(json!({"action":"save","id":post,"revision":revision,"body":"Second"}))
        .await
        .assert_status(409);
    app.assert_database_has("posts", json!({"id":post,"body":"First"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn members_delete_only_their_own_shared_posts_and_owners_delete_any(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Deleting shared drafts").await?;
    let (owners, owners_revision) = draft(&app, &team.owner, team.workspace, "owners-draft").await?;
    let (members, members_revision) = draft(&app, &team.member, team.workspace, "members-draft").await?;
    let (colleagues, colleagues_revision) = draft(&app, &team.colleague, team.workspace, "colleagues-draft").await?;
    let delete = |id, revision| json!({"action":"delete","id":id,"revision":revision});

    app.post(posts(team.workspace))
        .acting_as(&team.member)
        .json(delete(owners, owners_revision))
        .await
        .assert_status(403);
    app.post(posts(team.workspace))
        .acting_as(&team.member)
        .json(delete(colleagues, colleagues_revision))
        .await
        .assert_status(403);
    app.post(posts(team.workspace))
        .acting_as(&team.member)
        .json(delete(members, members_revision))
        .await
        .assert_ok();
    app.post(posts(team.workspace))
        .acting_as(&team.owner)
        .json(delete(colleagues, colleagues_revision))
        .await
        .assert_ok();

    app.assert_database_has("posts", json!({"id":owners})).await;
    app.assert_database_missing("posts", json!({"id":members})).await;
    app.assert_database_missing("posts", json!({"id":colleagues})).await;
    let page = app
        .get(format!("/w/{}/publishing", team.workspace))
        .acting_as(&team.member)
        .await;
    let inertia = page.assert_inertia();
    let entry = &inertia.prop("posts").expect("posts")[0];
    assert_eq!(entry["can_delete"], false, "a member may not delete the owner's draft");
    assert_eq!(entry["can_publish"], false, "nor send it");
    Ok(())
}

#[laravel::test]
async fn only_the_author_sends_a_shared_post_and_owners_cancel_it(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Sending shared posts").await?;
    for user in [&team.owner, &team.member, &team.colleague] {
        connect(&app, user, team.workspace).await;
    }
    let (post, revision) = draft(&app, &team.member, team.workspace, "to-send").await?;

    // Neither the owner nor a colleague sends it through their own connection.
    for user in [&team.owner, &team.colleague] {
        app.post(posts(team.workspace))
            .acting_as(user)
            .json(schedule(post, revision))
            .await
            .assert_status(403);
    }
    app.post(posts(team.workspace))
        .acting_as(&team.member)
        .json(schedule(post, revision))
        .await
        .assert_ok();
    app.assert_database_has("publications", json!({"post_id":post,"state":"scheduled"}))
        .await;

    // A colleague may not take it off the queue, by cancelling or by saving over it.
    let revision = current_revision(post).await?;
    app.post(posts(team.workspace))
        .acting_as(&team.colleague)
        .json(json!({"action":"cancel","id":post,"revision":revision}))
        .await
        .assert_status(403);
    app.post(posts(team.workspace))
        .acting_as(&team.colleague)
        .json(json!({"action":"save","id":post,"revision":revision,"body":"Unscheduled"}))
        .await
        .assert_status(403);
    app.assert_database_has("publications", json!({"post_id":post,"state":"scheduled"}))
        .await;

    // The owner may.
    app.post(posts(team.workspace))
        .acting_as(&team.owner)
        .json(json!({"action":"cancel","id":post,"revision":revision}))
        .await
        .assert_ok();
    app.assert_database_has("publications", json!({"post_id":post,"state":"cancelled"}))
        .await;
    app.assert_database_has("posts", json!({"id":post,"updated_by":team.owner.id}))
        .await;
    Ok(())
}

#[laravel::test]
async fn legacy_private_rows_stay_hidden_from_owners_and_new_members(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Legacy rows").await?;
    let (post, revision) = draft(&app, &team.member, team.workspace, "legacy-draft").await?;
    let image = upload(&app, &team.member, team.workspace, "legacy.png").await?;
    make_private("posts", post).await?;
    make_private("media_files", image).await?;
    // Joins after the change.
    let newcomer = User::factory().create().await?;
    add_member(team.workspace, &newcomer).await?;

    for user in [&team.owner, &team.colleague, &newcomer] {
        app.get(format!("/w/{}/publishing", team.workspace))
            .acting_as(user)
            .await
            .assert_inertia()
            .has_count("posts", 0);
        let response = app.get(format!("/w/{}/media", team.workspace)).acting_as(user).await;
        response.assert_ok();
        assert!(response.json()["files"].as_array().expect("media page").is_empty());
        app.get(format!("/w/{}/media/{image}", team.workspace))
            .acting_as(user)
            .await
            .assert_not_found();
        for action in [
            json!({"action":"save","id":post,"revision":revision,"body":"Seen"}),
            json!({"action":"delete","id":post,"revision":revision}),
        ] {
            app.post(posts(team.workspace))
                .acting_as(user)
                .json(action)
                .await
                .assert_not_found();
        }
    }
    let page = app
        .get(format!("/w/{}/publishing", team.workspace))
        .acting_as(&team.member)
        .await;
    let inertia = page.assert_inertia();
    inertia.has_count("posts", 1);
    let response = app
        .get(format!("/w/{}/media", team.workspace))
        .acting_as(&team.member)
        .await;
    response.assert_ok();
    assert_eq!(response.json()["files"].as_array().expect("media page").len(), 1);
    assert_eq!(inertia.prop("posts").expect("posts")[0]["visibility"], "private");
    Ok(())
}

#[laravel::test]
async fn shared_images_are_read_by_every_member_and_kept_out_of_private_reach(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Shared images").await?;
    let stranger = User::factory().create().await?;
    let elsewhere = create_workspace(&app, &stranger, "Image elsewhere").await?;
    let shared = upload(&app, &team.member, team.workspace, "shared.png").await?;
    let private = upload(&app, &team.member, team.workspace, "private.png").await?;
    make_private("media_files", private).await?;
    let root = format!("/w/{}", team.workspace);

    for user in [&team.owner, &team.colleague] {
        app.get(format!("{root}/media/{shared}"))
            .acting_as(user)
            .await
            .assert_ok();
    }
    for (path, user) in [
        (format!("{root}/media/{shared}"), &stranger),
        (format!("/w/{elsewhere}/media/{shared}"), &stranger),
        (format!("{root}/media/{private}"), &team.owner),
    ] {
        app.get(path).acting_as(user).await.assert_not_found();
    }

    // The owner attaches the member's shared image; nobody attaches a private one to a shared post.
    app.post(posts(team.workspace))
        .acting_as(&team.owner)
        .json(json!({"request_key":"with-shared","action":"save","body":"Uses it","media_ids":[shared]}))
        .await
        .assert_ok();
    app.post(posts(team.workspace))
        .acting_as(&team.member)
        .json(json!({"request_key":"with-private","action":"save","body":"Mine","media_ids":[private]}))
        .await
        .assert_status(422);
    app.post(posts(team.workspace))
        .acting_as(&team.owner)
        .json(json!({"request_key":"steals-private","action":"save","body":"Not mine","media_ids":[private]}))
        .await
        .assert_not_found();

    // Deleting a shared image: owners any, members their own (a used image stays, 409).
    let colleagues = upload(&app, &team.colleague, team.workspace, "colleague.png").await?;
    app.post(format!("{root}/media/{colleagues}/delete"))
        .acting_as(&team.member)
        .json(json!({}))
        .await
        .assert_status(403);
    app.post(format!("{root}/media/{shared}/delete"))
        .acting_as(&team.owner)
        .json(json!({}))
        .await
        .assert_status(409);
    app.post(format!("{root}/media/{colleagues}/delete"))
        .acting_as(&team.owner)
        .json(json!({}))
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn removing_a_member_keeps_shared_drafts_and_drops_private_rows(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Member leaves").await?;
    connect(&app, &team.member, team.workspace).await;
    let shared_image = upload(&app, &team.member, team.workspace, "stays.png").await?;
    let private_image = upload(&app, &team.member, team.workspace, "goes.png").await?;
    make_private("media_files", private_image).await?;
    let (kept, _) = draft(&app, &team.member, team.workspace, "kept-draft").await?;
    let (private, _) = draft(&app, &team.member, team.workspace, "private-draft").await?;
    make_private("posts", private).await?;
    let (pending, revision) = draft(&app, &team.member, team.workspace, "pending-post").await?;
    app.post(posts(team.workspace))
        .acting_as(&team.member)
        .json(schedule(pending, revision))
        .await
        .assert_ok();

    app.post(format!("/workspaces/{}/actions", team.workspace))
        .acting_as(&team.owner)
        .json(json!({"action":"remove","member_id":team.member.id}))
        .await
        .assert_ok();

    app.assert_database_missing("posts", json!({"id":private})).await;
    app.assert_database_missing("media_files", json!({"id":private_image}))
        .await;
    app.assert_database_has("posts", json!({"id":kept,"created_by":team.member.id}))
        .await;
    app.assert_database_has("media_files", json!({"id":shared_image})).await;
    app.assert_database_missing("social_connections", json!({"user_id":team.member.id}))
        .await;
    // Their credential left with them, so the pending post will not be sent.
    app.assert_database_has(
        "publications",
        json!({"post_id":pending,"state":"cancelled","error":"author_left"}),
    )
    .await;
    app.travel(2.minutes());
    worker::process(pending).await?;
    app.assert_database_count("publication_attempts", 0).await;

    // The rest of the team still sees the shared work, attributed to who wrote it.
    let page = app
        .get(format!("/w/{}/publishing", team.workspace))
        .acting_as(&team.colleague)
        .await;
    let inertia = page.assert_inertia();
    inertia.has_count("posts", 2);
    let response = app
        .get(format!("/w/{}/media", team.workspace))
        .acting_as(&team.colleague)
        .await;
    response.assert_ok();
    assert_eq!(response.json()["files"].as_array().expect("media page").len(), 1);
    for entry in inertia.prop("posts").expect("posts").as_array().expect("list") {
        assert_eq!(entry["author"], team.member.name.as_str());
        assert_eq!(entry["can_publish"], false);
    }
    // The owner tidies up after them.
    let revision = current_revision(kept).await?;
    app.post(posts(team.workspace))
        .acting_as(&team.owner)
        .json(json!({"action":"delete","id":kept,"revision":revision}))
        .await
        .assert_ok();
    // And the removed member reaches none of it.
    app.get(format!("/w/{}/media/{shared_image}", team.workspace))
        .acting_as(&team.member)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_shared_post_due_when_its_author_leaves_is_never_claimed(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Due at removal").await?;
    connect(&app, &team.member, team.workspace).await;
    let (post, revision) = draft(&app, &team.member, team.workspace, "due-at-removal").await?;
    app.post(posts(team.workspace))
        .acting_as(&team.member)
        .json(schedule(post, revision))
        .await
        .assert_ok();
    app.travel(2.minutes());
    let removal = db::table("workspace_memberships")
        .filter(col("workspace_id").eq(team.workspace))
        .filter(col("user_id").eq(team.member.id))
        .delete();
    // Two workers and the removal race; whatever the order, no attempt starts after the removal
    // and at most one claim is ever taken.
    let (removed, first, second) = tokio::join!(removal, worker::process(post), worker::process(post));
    removed?;
    first?;
    second?;
    let attempts: u64 = db::table("publication_attempts")
        .filter(col("post_id").eq(post))
        .count()
        .await?;
    assert!(attempts <= 1, "{attempts} claims");
    let state = db::table("publications")
        .filter(col("post_id").eq(post))
        .value::<String>("state")
        .await?
        .expect("publication");
    if attempts == 0 {
        assert_eq!(state, "cancelled");
    }
    worker::process(post).await?;
    let after: u64 = db::table("publication_attempts")
        .filter(col("post_id").eq(post))
        .count()
        .await?;
    assert_eq!(after, attempts, "no claim after the author left");
    Ok(())
}

#[laravel::test]
async fn deleting_an_account_detaches_its_images_from_other_members_posts(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Account deleted").await?;
    let image = upload(&app, &team.member, team.workspace, "borrowed.png").await?;
    app.post(posts(team.workspace))
        .acting_as(&team.owner)
        .json(json!({"request_key":"borrows-image","action":"save","body":"Borrowed","media_ids":[image]}))
        .await
        .assert_ok();
    let (post, _) = revision_of("borrows-image").await?;

    db::table("users").filter(col("id").eq(team.member.id)).delete().await?;

    app.assert_database_missing("media_files", json!({"id":image})).await;
    app.assert_database_has(
        "posts",
        json!({"id":post,"body":"Borrowed","media_id":null,"created_by":team.owner.id}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn a_private_post_never_uses_a_shared_image(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Private post, shared image").await?;
    let shared = upload(&app, &team.member, team.workspace, "own-shared.png").await?;
    let (post, revision) = draft(&app, &team.member, team.workspace, "own-private").await?;
    make_private("posts", post).await?;
    // Even its own author's shared image: otherwise the library would show it "in use" by a post
    // other members cannot see.
    app.post(posts(team.workspace))
        .acting_as(&team.member)
        .json(json!({"action":"save","id":post,"revision":revision,"body":"Private","media_ids":[shared]}))
        .await
        .assert_status(422);
    let response = app
        .get(format!("/w/{}/media", team.workspace))
        .acting_as(&team.owner)
        .await;
    response.assert_ok();
    assert_eq!(response.json()["files"][0]["attached"], false);
    Ok(())
}

#[laravel::test]
async fn teammates_with_the_same_image_keep_their_own_files_and_share_its_bytes(
    app: Application,
) -> laravel::Result<()> {
    let team = team(&app, "Same picture").await?;
    let path = format!("/w/{}/media", team.workspace);
    let mut ids = Vec::new();
    for user in [&team.owner, &team.member, &team.owner] {
        let response = app
            .post(&path)
            .acting_as(user)
            .attach("image", Attachment::from_data(png("team.png"), "team.png"))
            .await;
        response.assert_ok();
        ids.push(response.json()["id"].clone());
    }
    // Each author has one file of their own; the owner's second upload is their first file.
    assert_ne!(ids[0], ids[1]);
    assert_eq!(ids[0], ids[2]);
    app.assert_database_count("media_files", 2).await;
    app.assert_database_count("media_blobs", 1).await;

    let owner_file: uuid::Uuid = serde_json::from_value(ids[0].clone())?;
    app.post(format!("{path}/{owner_file}/delete"))
        .acting_as(&team.owner)
        .json(json!({}))
        .await
        .assert_ok();
    // The member's file still uses the bytes, so they stay.
    app.assert_database_count("media_blobs", 1).await;
    Ok(())
}

#[laravel::test]
async fn uploading_an_image_kept_private_makes_a_shared_copy(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Private original").await?;
    let private = upload(&app, &team.member, team.workspace, "kept.png").await?;
    make_private("media_files", private).await?;
    let response = app
        .post(format!("/w/{}/media", team.workspace))
        .acting_as(&team.member)
        .attach("image", Attachment::from_data(png("kept.png"), "kept.png"))
        .await;
    response.assert_ok().assert_json_path("duplicate", false);
    let shared: uuid::Uuid = serde_json::from_value(response.json()["id"].clone())?;
    assert_ne!(shared, private);
    // The new copy can go on a shared post, which the private file could not.
    app.post(posts(team.workspace))
        .acting_as(&team.member)
        .json(json!({"request_key":"uses-copy","action":"save","body":"Copy","media_ids":[shared]}))
        .await
        .assert_ok();
    app.assert_database_count("media_blobs", 1).await;
    Ok(())
}
