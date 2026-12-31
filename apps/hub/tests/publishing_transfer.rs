//! Step 4 of `docs/architecture/social-ownership-and-accounts.md`: an author moves their own
//! private posts, ideas and images to the workspace. A member asks and an owner approves; an
//! owner's own move applies at once. Undo makes private again only what nobody changed since.

mod support;

use app::models::User;
use laravel::{
    db::{self, col, values},
    http::client::Attachment,
    testing::{TestResponse, prelude::*},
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
    for user in [&member, &colleague] {
        db::table("workspace_memberships")
            .insert(values! { workspace_id: workspace, user_id: user.id, role: "member" })
            .await?;
    }
    Ok(Team {
        workspace,
        owner,
        member,
        colleague,
    })
}

fn transfers(workspace: uuid::Uuid) -> String {
    format!("/w/{workspace}/publishing/transfers")
}

async fn id_of(table: &'static str, column: &'static str, value: &str) -> laravel::Result<uuid::Uuid> {
    Ok(db::table(table)
        .filter(col(column).eq(value))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("row"))
}

async fn upload(app: &Application, user: &User, workspace: uuid::Uuid, name: &str) -> laravel::Result<uuid::Uuid> {
    app.post(format!("/w/{workspace}/media"))
        .acting_as(user)
        .attach("image", Attachment::from_data(png(name), name.to_owned()))
        .await
        .assert_ok();
    id_of("media_files", "name", name).await
}

/// Saves a post (`action: "save"`) as `user`, with an optional image.
async fn write(
    app: &Application,
    user: &User,
    workspace: uuid::Uuid,
    action: &str,
    key: &str,
    image: Option<uuid::Uuid>,
) -> laravel::Result<uuid::Uuid> {
    app.post(format!("/w/{workspace}/publishing/posts"))
        .acting_as(user)
        .json(json!({"request_key":key,"action":action,"body":format!("Body {key}"),"media_ids":image.into_iter().collect::<Vec<_>>()}))
        .await
        .assert_ok();
    id_of("posts", "request_key", key).await
}

/// Rows written before step 3 are private to their author.
async fn make_private(table: &'static str, id: uuid::Uuid) -> laravel::Result<()> {
    db::table(table)
        .filter(col("id").eq(id))
        .update(values! { visibility: "private" })
        .await?;
    Ok(())
}

/// Saves an idea as `user` on the content garden's board.
async fn think(app: &Application, user: &User, workspace: uuid::Uuid, key: &str) -> laravel::Result<uuid::Uuid> {
    app.post(format!("/w/{workspace}/ideas"))
        .acting_as(user)
        .json(json!({"request_key":key,"body":format!("Idea {key}")}))
        .await
        .assert_ok();
    id_of("ideas", "request_key", key).await
}

/// A legacy private post using a legacy private image, a private post without one and a private
/// idea, all by `user`.
struct Legacy {
    post: uuid::Uuid,
    image: uuid::Uuid,
    plain: uuid::Uuid,
    idea: uuid::Uuid,
}

async fn legacy(app: &Application, user: &User, workspace: uuid::Uuid, prefix: &str) -> laravel::Result<Legacy> {
    let image = upload(app, user, workspace, &format!("{prefix}.png")).await?;
    let post = write(app, user, workspace, "save", &format!("{prefix}-post"), Some(image)).await?;
    let plain = write(app, user, workspace, "save", &format!("{prefix}-plain"), None).await?;
    let idea = think(app, user, workspace, &format!("{prefix}-idea")).await?;
    for id in [post, plain] {
        make_private("posts", id).await?;
    }
    make_private("ideas", idea).await?;
    make_private("media_files", image).await?;
    Ok(Legacy {
        post,
        image,
        plain,
        idea,
    })
}

fn ask(posts: bool, ideas: bool, media: bool, dry_run: bool) -> serde_json::Value {
    json!({"posts":posts,"ideas":ideas,"media":media,"dry_run":dry_run})
}

async fn visibility(table: &'static str, id: uuid::Uuid) -> laravel::Result<String> {
    Ok(db::table(table)
        .filter(col("id").eq(id))
        .value::<String>("visibility")
        .await?
        .expect("row"))
}

/// Asks to move everything as the member and returns the waiting request's id.
async fn request_everything(app: &Application, team: &Team) -> laravel::Result<uuid::Uuid> {
    let response = app
        .post(transfers(team.workspace))
        .acting_as(&team.member)
        .json(ask(true, true, true, false))
        .await;
    response.assert_ok().assert_json_path("status", "pending");
    Ok(serde_json::from_value(response.json()["id"].clone())?)
}

async fn decide(app: &Application, team: &Team, user: &User, id: uuid::Uuid, approve: bool) -> TestResponse {
    app.post(format!("{}/{id}", transfers(team.workspace)))
        .acting_as(user)
        .json(json!({"approve":approve}))
        .await
}

async fn undo(app: &Application, team: &Team, user: &User, id: uuid::Uuid, dry_run: bool) -> TestResponse {
    app.post(format!("{}/{id}/undo", transfers(team.workspace)))
        .acting_as(user)
        .json(json!({"dry_run":dry_run}))
        .await
}

#[laravel::test]
async fn the_dry_run_counts_each_kind_and_names_what_blocks_the_move(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Dry run").await?;
    let rows = legacy(&app, &team.member, team.workspace, "dry").await?;
    app.post(format!("/w/{}/publishing/connect", team.workspace))
        .acting_as(&team.member)
        .json(json!({}))
        .await
        .assert_ok();
    let preview = |posts, ideas, media| {
        app.post(transfers(team.workspace))
            .acting_as(&team.member)
            .json(ask(posts, ideas, media, true))
    };

    let everything = preview(true, true, true).await;
    everything.assert_ok().assert_json(json!({
        "id":null,"status":"preview",
        "preview":{"posts":2,"ideas":1,"media":1,"connections":1,"schedules":0,"blockers":[]}
    }));
    // A shared post would keep a private image.
    preview(true, true, false)
        .await
        .assert_json_path("preview.blockers", json!([{"code":"posts_need_images","count":1}]));
    // A shared image would stay in use by a private post.
    preview(false, true, true)
        .await
        .assert_json_path("preview.blockers", json!([{"code":"images_used_elsewhere","count":1}]));
    preview(false, false, false)
        .await
        .assert_json_path("preview.blockers", json!([{"code":"nothing_to_share","count":0}]));

    // A dry run moves nothing and records nothing; a blocked move is refused.
    preview(true, true, false).await;
    app.post(transfers(team.workspace))
        .acting_as(&team.member)
        .json(ask(true, false, false, false))
        .await
        .assert_status(409);
    assert_eq!(visibility("posts", rows.post).await?, "private");
    assert_eq!(visibility("media_files", rows.image).await?, "private");
    app.assert_database_count("social_transfer_requests", 0).await;
    Ok(())
}

#[laravel::test]
async fn a_members_request_waits_for_an_owner_and_approval_shares_the_rows(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Approval").await?;
    let rows = legacy(&app, &team.member, team.workspace, "approved").await?;
    let id = request_everything(&app, &team).await?;
    // Asking again returns the waiting request.
    let again = app
        .post(transfers(team.workspace))
        .acting_as(&team.member)
        .json(ask(true, true, true, false))
        .await;
    again.assert_ok().assert_json_path("id", id);
    app.assert_database_count("social_transfer_requests", 1).await;

    // Until approved, the rows stay private and the owner sees counts, never the rows.
    let waiting = app.get(transfers(team.workspace)).acting_as(&team.owner).await;
    waiting
        .assert_ok()
        .assert_json_path("requests.0.author", team.member.name.as_str())
        .assert_json_path("requests.0.status", "pending")
        .assert_json_path("requests.0.can_decide", true)
        .assert_json_path("requests.0.preview.posts", 2);
    assert!(!waiting.text().contains("Body approved"));
    assert!(!waiting.text().contains(&rows.post.to_string()));
    app.get(format!("/w/{}/publishing", team.workspace))
        .acting_as(&team.owner)
        .await
        .assert_inertia()
        .has_count("posts", 0);

    // The author cannot approve their own request; another member cannot see it.
    decide(&app, &team, &team.member, id, true).await.assert_status(403);
    decide(&app, &team, &team.colleague, id, true).await.assert_status(404);
    app.get(transfers(team.workspace))
        .acting_as(&team.colleague)
        .await
        .assert_json_count_at("requests", 0);

    decide(&app, &team, &team.owner, id, true)
        .await
        .assert_ok()
        .assert_json_path("status", "applied");
    for id in [rows.post, rows.plain] {
        assert_eq!(visibility("posts", id).await?, "workspace");
    }
    assert_eq!(visibility("ideas", rows.idea).await?, "workspace");
    assert_eq!(visibility("media_files", rows.image).await?, "workspace");
    // The two posts in the post list and the idea on the board.
    app.get(format!("/w/{}/publishing", team.workspace))
        .acting_as(&team.owner)
        .await
        .assert_inertia()
        .has_count("posts", 2);
    app.get(format!("/w/{}/ideas", team.workspace))
        .acting_as(&team.owner)
        .await
        .assert_inertia()
        .has_count("board.ideas", 1);
    app.assert_database_has(
        "social_transfers",
        json!({"request_id":id,"entity":"idea","entity_id":rows.idea}),
    )
    .await;
    app.assert_database_count("social_transfers", 4).await;
    app.assert_database_has(
        "social_transfers",
        json!({"request_id":id,"entity":"media","entity_id":rows.image,
               "previous_visibility":"private","moved_by":team.owner.id}),
    )
    .await;
    app.assert_database_has(
        "social_transfer_requests",
        json!({"id":id,"status":"applied","decided_by":team.owner.id}),
    )
    .await;
    decide(&app, &team, &team.owner, id, true).await.assert_status(409);
    Ok(())
}

#[laravel::test]
async fn rejecting_moves_nothing_and_an_owner_moves_only_their_own_rows(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Rejection").await?;
    let members = legacy(&app, &team.member, team.workspace, "rejected").await?;
    let owners = legacy(&app, &team.owner, team.workspace, "owners").await?;
    let id = request_everything(&app, &team).await?;
    decide(&app, &team, &team.owner, id, false)
        .await
        .assert_ok()
        .assert_json_path("status", "rejected");
    decide(&app, &team, &team.owner, id, true).await.assert_status(409);
    assert_eq!(visibility("posts", members.post).await?, "private");
    app.assert_database_count("social_transfers", 0).await;

    // The owner's own move needs no approval and never touches the member's private rows.
    app.post(transfers(team.workspace))
        .acting_as(&team.owner)
        .json(ask(true, true, true, false))
        .await
        .assert_ok()
        .assert_json_path("status", "applied")
        .assert_json_path("preview.posts", 2);
    assert_eq!(visibility("posts", owners.post).await?, "workspace");
    assert_eq!(visibility("media_files", owners.image).await?, "workspace");
    for id in [members.post, members.plain] {
        assert_eq!(visibility("posts", id).await?, "private");
    }
    assert_eq!(visibility("ideas", members.idea).await?, "private");
    assert_eq!(visibility("media_files", members.image).await?, "private");
    app.assert_database_count("social_transfers", 4).await;
    Ok(())
}

#[laravel::test]
async fn undo_restores_unchanged_rows_and_reports_the_ones_changed_since(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Undo").await?;
    let rows = legacy(&app, &team.member, team.workspace, "undo").await?;
    let id = request_everything(&app, &team).await?;
    decide(&app, &team, &team.owner, id, true).await.assert_ok();

    // A colleague edits one post and the owner deletes the idea after the move.
    let revision = db::table("posts")
        .filter(col("id").eq(rows.plain))
        .value::<i64>("revision")
        .await?
        .expect("revision");
    app.post(format!("/w/{}/publishing/posts", team.workspace))
        .acting_as(&team.colleague)
        .json(json!({"action":"save","id":rows.plain,"revision":revision,"body":"Edited by a colleague"}))
        .await
        .assert_ok();
    app.post(format!("/w/{}/ideas/{}/delete", team.workspace, rows.idea))
        .acting_as(&team.owner)
        .json(json!({}))
        .await
        .assert_ok();

    let expected = json!({
        "restore_posts":1,"restore_media":1,"kept_posts":1,"kept_media":0,"missing":1,"blockers":[]
    });
    undo(&app, &team, &team.member, id, true).await.assert_status(403);
    undo(&app, &team, &team.owner, id, true)
        .await
        .assert_ok()
        .assert_json(&expected);
    assert_eq!(visibility("posts", rows.post).await?, "workspace");

    undo(&app, &team, &team.owner, id, false)
        .await
        .assert_ok()
        .assert_json(&expected);
    assert_eq!(visibility("posts", rows.post).await?, "private");
    assert_eq!(visibility("media_files", rows.image).await?, "private");
    assert_eq!(visibility("posts", rows.plain).await?, "workspace");
    for (entity_id, outcome) in [
        (rows.post, "restored"),
        (rows.image, "restored"),
        (rows.plain, "changed"),
        (rows.idea, "missing"),
    ] {
        app.assert_database_has(
            "social_transfers",
            json!({"request_id":id,"entity_id":entity_id,"undo_outcome":outcome}),
        )
        .await;
    }
    app.assert_database_has(
        "social_transfer_requests",
        json!({"id":id,"status":"undone","undone_by":team.owner.id}),
    )
    .await;
    // The restored post is the member's own again: the owner no longer sees it.
    app.get(format!("/w/{}/publishing", team.workspace))
        .acting_as(&team.owner)
        .await
        .assert_inertia()
        .has_count("posts", 1);
    undo(&app, &team, &team.owner, id, false).await.assert_status(409);
    Ok(())
}

#[laravel::test]
async fn an_image_a_teammate_now_uses_keeps_its_posts_shared_on_undo(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Borrowed image").await?;
    let rows = legacy(&app, &team.member, team.workspace, "borrowed").await?;
    let id = request_everything(&app, &team).await?;
    decide(&app, &team, &team.owner, id, true).await.assert_ok();
    let teammates = write(
        &app,
        &team.colleague,
        team.workspace,
        "save",
        "uses-it",
        Some(rows.image),
    )
    .await?;

    undo(&app, &team, &team.owner, id, false)
        .await
        .assert_ok()
        .assert_json_path("restore_posts", 2)
        .assert_json_path("kept_posts", 1)
        .assert_json_path("kept_media", 1);
    assert_eq!(visibility("media_files", rows.image).await?, "workspace");
    assert_eq!(visibility("posts", rows.post).await?, "workspace");
    assert_eq!(visibility("posts", rows.plain).await?, "private");
    assert_eq!(visibility("posts", teammates).await?, "workspace");
    assert_eq!(visibility("ideas", rows.idea).await?, "private");
    Ok(())
}

#[laravel::test]
async fn leaving_cancels_a_waiting_request_and_blocks_undoing_an_applied_one(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Leaving").await?;
    legacy(&app, &team.member, team.workspace, "leaving").await?;
    let waiting = request_everything(&app, &team).await?;
    let colleagues = legacy(&app, &team.colleague, team.workspace, "colleague").await?;
    let applied = {
        let response = app
            .post(transfers(team.workspace))
            .acting_as(&team.colleague)
            .json(ask(true, true, true, false))
            .await;
        let id: uuid::Uuid = serde_json::from_value(response.json()["id"].clone())?;
        decide(&app, &team, &team.owner, id, true).await.assert_ok();
        id
    };

    for user in [&team.member, &team.colleague] {
        app.post(format!("/workspaces/{}/actions", team.workspace))
            .acting_as(&team.owner)
            .json(json!({"action":"remove","member_id":user.id}))
            .await
            .assert_ok();
    }
    app.assert_database_has("social_transfer_requests", json!({"id":waiting,"status":"cancelled"}))
        .await;
    decide(&app, &team, &team.owner, waiting, true).await.assert_status(409);

    // Restored rows would be private to someone no longer here, so they stay shared.
    undo(&app, &team, &team.owner, applied, true)
        .await
        .assert_ok()
        .assert_json_path("blockers", json!([{"code":"author_left","count":0}]));
    undo(&app, &team, &team.owner, applied, false).await.assert_status(409);
    assert_eq!(visibility("posts", colleagues.post).await?, "workspace");
    Ok(())
}

#[laravel::test]
async fn other_workspaces_get_404_on_every_transfer_route(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Isolated").await?;
    legacy(&app, &team.member, team.workspace, "isolated").await?;
    let id = request_everything(&app, &team).await?;
    let stranger = User::factory().create().await?;
    let elsewhere = create_workspace(&app, &stranger, "Elsewhere").await?;

    for workspace in [team.workspace, elsewhere] {
        let base = transfers(workspace);
        if workspace == team.workspace {
            app.get(&base).acting_as(&stranger).await.assert_status(404);
            app.post(&base)
                .acting_as(&stranger)
                .json(ask(true, true, true, true))
                .await
                .assert_status(404);
        }
        app.post(format!("{base}/{id}"))
            .acting_as(&stranger)
            .json(json!({"approve":true}))
            .await
            .assert_status(404);
        app.post(format!("{base}/{id}/undo"))
            .acting_as(&stranger)
            .json(json!({"dry_run":true}))
            .await
            .assert_status(404);
    }
    // The stranger's own workspace lists nothing of the team's.
    app.get(transfers(elsewhere))
        .acting_as(&stranger)
        .await
        .assert_ok()
        .assert_json_count_at("requests", 0);
    app.assert_database_has("social_transfer_requests", json!({"id":id,"status":"pending"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn approval_that_something_now_blocks_says_why_and_keeps_the_request_waiting(
    app: Application,
) -> laravel::Result<()> {
    let team = team(&app, "Blocked approval").await?;
    let plain = write(&app, &team.member, team.workspace, "save", "blocked-plain", None).await?;
    make_private("posts", plain).await?;
    let id = {
        let response = app
            .post(transfers(team.workspace))
            .acting_as(&team.member)
            .json(ask(true, false, false, false))
            .await;
        response.assert_ok().assert_json_path("status", "pending");
        serde_json::from_value::<uuid::Uuid>(response.json()["id"].clone())?
    };
    // After asking, the post gains a private image the request does not move.
    let image = upload(&app, &team.member, team.workspace, "late.png").await?;
    make_private("media_files", image).await?;
    db::table("post_media")
        .insert(values! { post_id: plain, workspace_id: team.workspace, media_id: image, position: 0_i16 })
        .await?;

    decide(&app, &team, &team.owner, id, true)
        .await
        .assert_status(409)
        .assert_json_path("preview.blockers", json!([{"code":"posts_need_images","count":1}]));
    app.assert_database_has("social_transfer_requests", json!({"id":id,"status":"pending"}))
        .await;
    assert_eq!(visibility("posts", plain).await?, "private");
    app.assert_database_count("social_transfers", 0).await;
    Ok(())
}
