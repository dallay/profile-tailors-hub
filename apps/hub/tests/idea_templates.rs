//! Templates in the content garden (`docs/architecture/ideas-content-garden.md`): reusable starting
//! points, each shared with the workspace or private to its author, with the same rules as ideas.

mod support;

use app::models::User;
use laravel::{
    db::{self, col, values},
    testing::prelude::*,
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

fn templates(workspace: uuid::Uuid) -> String {
    format!("/w/{workspace}/ideas/templates")
}

async fn create(app: &Application, user: &User, workspace: uuid::Uuid, input: Value) -> uuid::Uuid {
    let response = app.post(templates(workspace)).acting_as(user).json(input).await;
    response.assert_ok();
    let id: Value = response.json();
    uuid::Uuid::parse_str(id["id"].as_str().expect("id")).expect("uuid")
}

/// The titles of the templates a reader sees, in page order.
async fn titles(app: &Application, user: &User, workspace: uuid::Uuid) -> Vec<String> {
    let library = app
        .get(templates(workspace))
        .acting_as(user)
        .await
        .assert_header("cache-control", "private, no-store")
        .assert_inertia()
        .prop("library")
        .expect("library")
        .clone();
    library["templates"]
        .as_array()
        .expect("templates")
        .iter()
        .map(|template| template["title"].as_str().expect("title").to_owned())
        .collect()
}

#[laravel::test]
async fn templates_are_shared_unless_private_and_strangers_see_none(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Template visibility").await?;
    create(
        &app,
        &team.member,
        team.workspace,
        json!({"title":"Launch thread","icon":"🚀","description":"  When a feature ships  ","body":"1/ We shipped"}),
    )
    .await;
    app.assert_database_has(
        "idea_templates",
        json!({"title":"Launch thread","icon":"🚀","description":"When a feature ships","visibility":"workspace"}),
    )
    .await;
    let private = create(
        &app,
        &team.member,
        team.workspace,
        json!({"title":"My draft voice","private":true}),
    )
    .await;

    let mut seen = titles(&app, &team.member, team.workspace).await;
    seen.sort();
    assert_eq!(seen, ["Launch thread", "My draft voice"]);
    // Another author's private template is hidden from everyone, owners included.
    assert_eq!(titles(&app, &team.owner, team.workspace).await, ["Launch thread"]);
    let item = format!("{}/{private}", templates(team.workspace));
    app.post(&item)
        .acting_as(&team.owner)
        .json(json!({"title":"Taken","revision":1}))
        .await
        .assert_not_found();
    app.post(format!("{item}/delete"))
        .acting_as(&team.owner)
        .json(json!({}))
        .await
        .assert_not_found();

    let stranger = User::factory().create().await?;
    app.get(templates(team.workspace))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.post(templates(team.workspace))
        .acting_as(&stranger)
        .json(json!({"title":"Not mine"}))
        .await
        .assert_not_found();
    // A template id from another workspace is not found in this one.
    let elsewhere = team_workspace(&app, &team.owner).await?;
    app.post(format!("{}/{private}", templates(elsewhere)))
        .acting_as(&team.owner)
        .json(json!({"title":"Wrong place","revision":1}))
        .await
        .assert_not_found();
    Ok(())
}

async fn team_workspace(app: &Application, owner: &User) -> laravel::Result<uuid::Uuid> {
    create_workspace(app, owner, "Another garden").await
}

#[laravel::test]
async fn members_edit_shared_templates_and_delete_only_their_own(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Template edits").await?;
    let template = create(
        &app,
        &team.owner,
        team.workspace,
        json!({"title":"Weekly recap","body":"This week"}),
    )
    .await;
    let item = format!("{}/{template}", templates(team.workspace));

    app.post(&item)
        .acting_as(&team.member)
        .json(json!({"title":"Weekly recap","body":"This week, in three lines","revision":1}))
        .await
        .assert_ok()
        .assert_json_path("revision", 2);
    app.assert_database_has(
        "idea_templates",
        json!({"id":template,"revision":2,"updated_by":team.member.id}),
    )
    .await;
    // An editor that started before that save gets a conflict to reload, not an overwrite.
    app.post(&item)
        .acting_as(&team.owner)
        .json(json!({"title":"Stale","revision":1}))
        .await
        .assert_status(409);

    app.post(format!("{item}/delete"))
        .acting_as(&team.member)
        .json(json!({}))
        .await
        .assert_forbidden();
    app.post(format!("{item}/delete"))
        .acting_as(&team.owner)
        .json(json!({}))
        .await
        .assert_ok();
    app.assert_database_count("idea_templates", 0).await;
    Ok(())
}

#[laravel::test]
async fn a_template_needs_a_single_line_name_an_emoji_icon_and_fits_its_limits(
    app: Application,
) -> laravel::Result<()> {
    let team = team(&app, "Template input").await?;
    for input in [
        json!({"title":"   ","body":"No name"}),
        json!({"title":"Two\nlines"}),
        json!({"title":"x".repeat(121)}),
    ] {
        app.post(templates(team.workspace))
            .acting_as(&team.member)
            .json(input)
            .await
            .assert_invalid(&["title"]);
    }
    app.post(templates(team.workspace))
        .acting_as(&team.member)
        .json(json!({"title":"Long","body":"x".repeat(5001)}))
        .await
        .assert_invalid(&["body"]);
    for icon in [
        "idea".to_owned(),
        "é".to_owned(),
        "１２".to_owned(),
        "🚀 🚀".to_owned(),
        "🚀".repeat(17),
    ] {
        app.post(templates(team.workspace))
            .acting_as(&team.member)
            .json(json!({"title":"Icon","icon":icon}))
            .await
            .assert_invalid(&["icon"]);
    }
    app.post(templates(team.workspace))
        .acting_as(&team.member)
        .json(json!({"title":"Described","description":"Two\nlines"}))
        .await
        .assert_invalid(&["description"]);
    app.assert_database_count("idea_templates", 0).await;
    // Emoji Unicode files as letters, and ones built from several code points, still fit.
    for icon in ["ℹ️", "🅰️", "👩‍💻", "🏳️‍🌈"] {
        app.post(templates(team.workspace))
            .acting_as(&team.member)
            .json(json!({"title":"Emoji","icon":icon}))
            .await
            .assert_ok();
    }
    Ok(())
}

#[laravel::test]
async fn the_newest_change_comes_first_and_a_leaving_member_takes_their_private_templates(
    app: Application,
) -> laravel::Result<()> {
    let team = team(&app, "Template order").await?;
    let first = create(&app, &team.member, team.workspace, json!({"title":"First"})).await;
    create(&app, &team.member, team.workspace, json!({"title":"Second"})).await;
    create(
        &app,
        &team.member,
        team.workspace,
        json!({"title":"Mine only","private":true}),
    )
    .await;
    app.post(format!("{}/{first}", templates(team.workspace)))
        .acting_as(&team.owner)
        .json(json!({"title":"First, revised","revision":1}))
        .await
        .assert_ok();
    // Every save, the edit included, shares one second: the edit still comes first.
    db::transaction(async move |tx| {
        tx.query("UPDATE idea_templates SET created_at=1, updated_at=1")
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    assert_eq!(
        titles(&app, &team.owner, team.workspace).await,
        ["First, revised", "Second"]
    );

    db::table("workspace_memberships")
        .filter(col("workspace_id").eq(team.workspace))
        .filter(col("user_id").eq(team.member.id))
        .delete()
        .await?;
    app.assert_database_count("idea_templates", 2).await;
    app.assert_database_missing("idea_templates", json!({"title":"Mine only"}))
        .await;
    Ok(())
}
