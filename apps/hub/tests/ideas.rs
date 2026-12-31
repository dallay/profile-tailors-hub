//! The content garden's board (`docs/architecture/ideas-content-garden.md`): ideas in groups,
//! with tags and images, each shared with the workspace or private to its author.

mod support;

use app::models::User;
use laravel::{
    db::{self, col, values},
    http::client::Attachment,
    testing::{TestResponse, prelude::*},
};
use serde_json::Value;
use support::create_workspace;

struct Team {
    workspace: uuid::Uuid,
    owner: User,
    member: User,
}

async fn team(app: &Application, name: &str) -> laravel::Result<Team> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let workspace = create_workspace(app, &owner, name).await?;
    db::table("workspace_memberships")
        .insert(values! { workspace_id: workspace, user_id: member.id, role: "member" })
        .await?;
    Ok(Team {
        workspace,
        owner,
        member,
    })
}

fn ideas(workspace: uuid::Uuid) -> String {
    format!("/w/{workspace}/ideas")
}

async fn create(app: &Application, user: &User, workspace: uuid::Uuid, input: Value) -> uuid::Uuid {
    let response = app.post(ideas(workspace)).acting_as(user).json(input).await;
    response.assert_ok();
    let id: Value = response.json();
    uuid::Uuid::parse_str(id["id"].as_str().expect("id")).expect("uuid")
}

async fn board(app: &Application, user: &User, workspace: uuid::Uuid) -> Value {
    app.get(ideas(workspace))
        .acting_as(user)
        .await
        .assert_header("cache-control", "private, no-store")
        .assert_inertia()
        .prop("board")
        .expect("board")
        .clone()
}

/// The ids of the ideas in one column, top to bottom.
fn column(board: &Value, group: Option<&str>) -> Vec<String> {
    board["ideas"]
        .as_array()
        .expect("ideas")
        .iter()
        .filter(|idea| idea["groupId"].as_str() == group)
        .map(|idea| idea["id"].as_str().expect("id").to_owned())
        .collect()
}

async fn place(app: &Application, user: &User, workspace: uuid::Uuid, idea: uuid::Uuid, input: Value) -> TestResponse {
    app.post(format!("{}/{idea}/placement", ideas(workspace)))
        .acting_as(user)
        .json(input)
        .await
}

#[laravel::test]
async fn a_new_workspace_starts_with_three_columns_and_strangers_see_nothing(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Garden columns").await?;
    let board = board(&app, &team.member, team.workspace).await;
    let presets: Vec<_> = board["groups"]
        .as_array()
        .expect("groups")
        .iter()
        .map(|group| group["preset"].as_str().expect("preset").to_owned())
        .collect();
    assert_eq!(presets, ["todo", "in_progress", "done"]);
    assert_eq!(board["ideas"], json!([]));

    let stranger = User::factory().create().await?;
    app.get(ideas(team.workspace))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.post(ideas(team.workspace))
        .acting_as(&stranger)
        .json(json!({"body":"Not mine"}))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn ideas_are_shared_unless_private_and_a_private_one_stays_hidden(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Garden visibility").await?;
    let shared = create(
        &app,
        &team.member,
        team.workspace,
        json!({"title":"Shared","body":"For everyone"}),
    )
    .await;
    let private = create(
        &app,
        &team.member,
        team.workspace,
        json!({"body":"Only mine","private":true}),
    )
    .await;
    app.assert_database_has("ideas", json!({"id":shared,"visibility":"workspace"}))
        .await;
    app.assert_database_has("ideas", json!({"id":private,"visibility":"private"}))
        .await;

    assert_eq!(column(&board(&app, &team.member, team.workspace).await, None).len(), 2);
    // Owners included: a private idea is its author's alone.
    let seen = board(&app, &team.owner, team.workspace).await;
    assert_eq!(column(&seen, None), [shared.to_string()]);
    assert_eq!(seen["ideas"][0]["mine"], false);
    assert_eq!(seen["ideas"][0]["canDelete"], true);
    let item = format!("{}/{private}", ideas(team.workspace));
    app.get(&item).acting_as(&team.owner).await.assert_not_found();
    app.post(&item)
        .acting_as(&team.owner)
        .json(json!({"body":"Peek","revision":1}))
        .await
        .assert_not_found();
    app.post(format!("{item}/delete"))
        .acting_as(&team.owner)
        .json(json!({}))
        .await
        .assert_not_found();
    place(&app, &team.owner, team.workspace, private, json!({}))
        .await
        .assert_not_found();
    // Naming a hidden idea as a neighbour answers as if it did not exist.
    let owners = create(&app, &team.owner, team.workspace, json!({"body":"Owner's"})).await;
    place(&app, &team.owner, team.workspace, owners, json!({"before":private}))
        .await
        .assert_status(422);
    place(
        &app,
        &team.owner,
        team.workspace,
        owners,
        json!({"before":uuid::Uuid::nil()}),
    )
    .await
    .assert_status(422);

    app.get(&item)
        .acting_as(&team.member)
        .await
        .assert_ok()
        .assert_header("cache-control", "private, no-store")
        .assert_json_path("idea.body", "Only mine");
    app.post(ideas(team.workspace))
        .acting_as(&team.member)
        .json(json!({"title":"  "}))
        .await
        .assert_status(422);
    // An address that percent-encoding stretches past the column's limit is refused, not a 500.
    let long = format!("https://example.test/{}", "😀".repeat(300));
    app.post(ideas(team.workspace))
        .acting_as(&team.member)
        .json(json!({"title":"Link","source_url":long}))
        .await
        .assert_invalid(&["source_url"]);
    Ok(())
}

#[laravel::test]
async fn members_edit_shared_ideas_and_delete_only_their_own(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Garden edits").await?;
    let idea = create(&app, &team.owner, team.workspace, json!({"body":"Owner's idea"})).await;
    let item = format!("{}/{idea}", ideas(team.workspace));

    app.post(&item)
        .acting_as(&team.member)
        .json(json!({"title":"Sharper","body":"Edited by a member","revision":1}))
        .await
        .assert_ok()
        .assert_json_path("revision", 2);
    app.assert_database_has(
        "ideas",
        json!({"id":idea,"title":"Sharper","revision":2,"updated_by":team.member.id}),
    )
    .await;
    // An editor that started before that save gets a conflict to reload, not an overwrite.
    app.post(&item)
        .acting_as(&team.owner)
        .json(json!({"body":"Stale","revision":1}))
        .await
        .assert_status(409);

    app.post(format!("{item}/delete"))
        .acting_as(&team.member)
        .json(json!({}))
        .await
        .assert_forbidden();
    let own = create(&app, &team.member, team.workspace, json!({"body":"Member's idea"})).await;
    app.post(format!("{}/{own}/delete", ideas(team.workspace)))
        .acting_as(&team.member)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(format!("{item}/delete"))
        .acting_as(&team.owner)
        .json(json!({}))
        .await
        .assert_ok();
    app.assert_database_count("ideas", 0).await;
    Ok(())
}

#[laravel::test]
async fn a_retried_request_saves_one_idea(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Garden retries").await?;
    let input = json!({"body":"Once","request_key":"composer-1"});
    let first = create(&app, &team.member, team.workspace, input.clone()).await;
    let second = create(&app, &team.member, team.workspace, input).await;
    assert_eq!(first, second);
    app.assert_database_count("ideas", 1).await;
    Ok(())
}

#[laravel::test]
async fn moving_an_idea_orders_its_column_and_renumbers_when_gaps_run_out(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Garden order").await?;
    let todo = board(&app, &team.owner, team.workspace).await["groups"][0]["id"]
        .as_str()
        .expect("todo")
        .to_owned();
    let todo_id = uuid::Uuid::parse_str(&todo).expect("uuid");
    let mut created = Vec::new();
    for n in 0..3 {
        created.push(
            create(
                &app,
                &team.owner,
                team.workspace,
                json!({"body":format!("Idea {n}"),"group_id":todo_id}),
            )
            .await,
        );
    }
    let [a, b, c] = created[..] else { unreachable!() };
    let order = |ids: &[uuid::Uuid]| ids.iter().map(uuid::Uuid::to_string).collect::<Vec<_>>();
    assert_eq!(
        column(&board(&app, &team.owner, team.workspace).await, Some(&todo)),
        order(&[a, b, c])
    );

    place(
        &app,
        &team.member,
        team.workspace,
        c,
        json!({"group_id":todo_id,"before":a}),
    )
    .await
    .assert_ok();
    assert_eq!(
        column(&board(&app, &team.owner, team.workspace).await, Some(&todo)),
        order(&[c, a, b])
    );

    // Crowd the column until two neighbours sit one apart; the next move renumbers it.
    db::table("ideas")
        .filter(col("id").eq(c))
        .update(values! { position: 1 })
        .await?;
    db::table("ideas")
        .filter(col("id").eq(a))
        .update(values! { position: 2 })
        .await?;
    place(
        &app,
        &team.member,
        team.workspace,
        b,
        json!({"group_id":todo_id,"before":a}),
    )
    .await
    .assert_ok();
    assert_eq!(
        column(&board(&app, &team.owner, team.workspace).await, Some(&todo)),
        order(&[c, b, a])
    );
    let positions = db::query!("SELECT position FROM ideas ORDER BY position")
        .select()
        .await?
        .into_iter()
        .map(|row| row.try_get::<i64>("position"))
        .collect::<laravel::Result<Vec<_>>>()?;
    assert_eq!(positions, [1024, 2048, 3072]);

    // To the end of Unassigned, keeping its revision: moving is not editing.
    place(&app, &team.member, team.workspace, a, json!({}))
        .await
        .assert_ok();
    let seen = board(&app, &team.owner, team.workspace).await;
    assert_eq!(column(&seen, None), order(&[a]));
    app.assert_database_has("ideas", json!({"id":a,"revision":1})).await;

    place(
        &app,
        &team.member,
        team.workspace,
        a,
        json!({"group_id":todo_id,"before":a}),
    )
    .await
    .assert_status(422);
    place(
        &app,
        &team.member,
        team.workspace,
        a,
        json!({"group_id":team_workspace_group(&app).await?}),
    )
    .await
    .assert_status(422);
    Ok(())
}

#[laravel::test]
async fn simultaneous_moves_into_one_column_take_distinct_places(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Garden race").await?;
    let first = create(&app, &team.owner, team.workspace, json!({"body":"First"})).await;
    let second = create(&app, &team.member, team.workspace, json!({"body":"Second"})).await;
    let done = board(&app, &team.owner, team.workspace).await["groups"][2]["id"]
        .as_str()
        .map(|id| uuid::Uuid::parse_str(id).expect("uuid"))
        .expect("done");
    let (one, two) = tokio::join!(
        place(&app, &team.owner, team.workspace, first, json!({"group_id":done})),
        place(&app, &team.member, team.workspace, second, json!({"group_id":done})),
    );
    one.assert_ok();
    two.assert_ok();
    let distinct = db::query!("SELECT count(DISTINCT position) FROM ideas")
        .scalar::<i64>()
        .await?;
    assert_eq!(distinct, Some(2));
    Ok(())
}

#[laravel::test]
async fn groups_are_the_workspaces_and_a_deleted_one_hands_its_ideas_to_unassigned(
    app: Application,
) -> laravel::Result<()> {
    let team = team(&app, "Garden groups").await?;
    let groups = format!("{}/groups", ideas(team.workspace));
    let response = app
        .post(&groups)
        .acting_as(&team.member)
        .json(json!({"name":"Backlog"}))
        .await;
    response.assert_ok();
    let backlog: Value = response.json();
    let backlog = backlog["id"].as_str().expect("id").to_owned();
    let backlog_id = uuid::Uuid::parse_str(&backlog).expect("uuid");
    app.post(&groups)
        .acting_as(&team.member)
        .json(json!({"name":"  "}))
        .await
        .assert_status(422);

    let waiting = create(&app, &team.owner, team.workspace, json!({"body":"Already unassigned"})).await;
    let moved = create(
        &app,
        &team.owner,
        team.workspace,
        json!({"body":"In backlog","group_id":backlog_id}),
    )
    .await;
    let seen = board(&app, &team.owner, team.workspace).await;
    assert_eq!(seen["groups"][3]["name"], "Backlog");

    // A starting group renamed keeps the name it was given.
    let todo = seen["groups"][0]["id"].as_str().expect("todo").to_owned();
    app.post(format!("{groups}/{todo}"))
        .acting_as(&team.member)
        .json(json!({"name":"Next up"}))
        .await
        .assert_ok();
    app.assert_database_has("idea_groups", json!({"id":todo,"name":"Next up","preset":"todo"}))
        .await;

    // Members delete only the groups they added; owners delete any.
    app.post(format!("{groups}/{todo}/delete"))
        .acting_as(&team.member)
        .json(json!({}))
        .await
        .assert_forbidden();
    app.post(format!("{groups}/{backlog}/delete"))
        .acting_as(&team.member)
        .json(json!({}))
        .await
        .assert_ok();
    assert_eq!(
        column(&board(&app, &team.owner, team.workspace).await, None),
        [waiting.to_string(), moved.to_string()]
    );
    app.post(format!("{groups}/{todo}/delete"))
        .acting_as(&team.owner)
        .json(json!({}))
        .await
        .assert_ok();
    let other = team_workspace_group(&app).await?;
    app.post(format!("{groups}/{other}/delete"))
        .acting_as(&team.owner)
        .json(json!({}))
        .await
        .assert_not_found();
    Ok(())
}

/// A group of a workspace nobody in these tests belongs to.
async fn team_workspace_group(app: &Application) -> laravel::Result<uuid::Uuid> {
    let stranger = User::factory().create().await?;
    let elsewhere = create_workspace(app, &stranger, "Someone else's garden").await?;
    Ok(db::table("idea_groups")
        .filter(col("workspace_id").eq(elsewhere))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("group"))
}

#[laravel::test]
async fn tags_are_named_once_per_workspace_and_attach_only_there(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Garden tags").await?;
    let tags = format!("{}/tags", ideas(team.workspace));
    let response = app
        .post(&tags)
        .acting_as(&team.member)
        .json(json!({"name":"Kotlin","color":"orange"}))
        .await;
    response.assert_ok();
    let kotlin: Value = response.json();
    let kotlin = uuid::Uuid::parse_str(kotlin["id"].as_str().expect("id")).expect("uuid");
    app.post(&tags)
        .acting_as(&team.owner)
        .json(json!({"name":"kotlin","color":"blue"}))
        .await
        .assert_status(422);
    app.post(&tags)
        .acting_as(&team.owner)
        .json(json!({"name":"Rust","color":"chartreuse"}))
        .await
        .assert_status(422);

    let idea = create(
        &app,
        &team.owner,
        team.workspace,
        json!({"body":"Tagged","tag_ids":[kotlin]}),
    )
    .await;
    app.assert_database_has("idea_tag_links", json!({"idea_id":idea,"tag_id":kotlin}))
        .await;
    let seen = board(&app, &team.owner, team.workspace).await;
    assert_eq!(seen["ideas"][0]["tagIds"], json!([kotlin]));
    assert_eq!(seen["tags"][0]["name"], "Kotlin");
    assert_eq!(seen["tags"][0]["canDelete"], true);

    let stranger = User::factory().create().await?;
    let elsewhere = create_workspace(&app, &stranger, "Foreign tags").await?;
    let response = app
        .post(format!("{}/tags", ideas(elsewhere)))
        .acting_as(&stranger)
        .json(json!({"name":"Foreign","color":"gray"}))
        .await;
    let foreign: Value = response.json();
    app.post(format!("{}/{idea}", ideas(team.workspace)))
        .acting_as(&team.owner)
        .json(json!({"body":"Tagged","revision":1,"tag_ids":[foreign["id"]]}))
        .await
        .assert_status(422);

    app.post(format!("{tags}/{kotlin}/delete"))
        .acting_as(&team.owner)
        .json(json!({}))
        .await
        .assert_ok();
    app.assert_database_count("idea_tag_links", 0).await;
    Ok(())
}

fn png(seed: u8) -> Vec<u8> {
    let mut buffer = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(2, 2, image::Rgb([seed, 40, 90])))
        .write_to(&mut buffer, image::ImageFormat::Png)
        .unwrap();
    buffer.into_inner()
}

#[laravel::test]
async fn an_idea_keeps_images_its_readers_may_see_and_holds_them_in_the_library(
    app: Application,
) -> laravel::Result<()> {
    let team = team(&app, "Garden images").await?;
    app.post(format!("/w/{}/media", team.workspace))
        .acting_as(&team.owner)
        .attach("image", Attachment::from_data(png(1), "cover.png".to_owned()))
        .await
        .assert_ok();
    let image = db::table("media_files")
        .filter(col("name").eq("cover.png"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("image");
    let visibility = db::table("media_files")
        .filter(col("id").eq(image))
        .value::<String>("visibility")
        .await?
        .expect("visibility");

    let idea = create(
        &app,
        &team.owner,
        team.workspace,
        json!({"body":"With a picture","media_ids":[image]}),
    )
    .await;
    assert_eq!(visibility, "workspace", "uploads are shared like new ideas");
    app.assert_database_has("idea_media", json!({"idea_id":idea,"media_id":image,"position":0}))
        .await;
    // A private idea cannot show a shared image, as a private post cannot.
    app.post(ideas(team.workspace))
        .acting_as(&team.owner)
        .json(json!({"body":"Mine","private":true,"media_ids":[image]}))
        .await
        .assert_status(422);
    app.post(format!("/w/{}/media/{image}/delete", team.workspace))
        .acting_as(&team.owner)
        .json(json!({}))
        .await
        .assert_status(409);
    Ok(())
}

#[laravel::test]
async fn a_member_who_leaves_takes_their_private_ideas_and_social_no_longer_saves_ideas(
    app: Application,
) -> laravel::Result<()> {
    let team = team(&app, "Garden leaving").await?;
    let shared = create(&app, &team.member, team.workspace, json!({"body":"Stays"})).await;
    create(
        &app,
        &team.member,
        team.workspace,
        json!({"body":"Leaves","private":true}),
    )
    .await;
    db::table("workspace_memberships")
        .filter(col("workspace_id").eq(team.workspace))
        .filter(col("user_id").eq(team.member.id))
        .delete()
        .await?;
    app.assert_database_count("ideas", 1).await;
    app.assert_database_has("ideas", json!({"id":shared})).await;

    app.post(format!("/w/{}/publishing/posts", team.workspace))
        .acting_as(&team.owner)
        .json(json!({"action":"idea","request_key":"old-idea","body":"Old way"}))
        .await
        .assert_status(422);
    app.get(format!("/w/{}/publishing?view=ideas", team.workspace))
        .acting_as(&team.owner)
        .await
        .assert_redirect_to(ideas(team.workspace));
    Ok(())
}
