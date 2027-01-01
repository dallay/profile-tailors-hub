//! Platform administrators switch products on and off, for everyone or for one workspace.

mod support;

use app::models::User;
use laravel::{
    db::{self, col, values},
    http::StatusCode,
    testing::prelude::*,
};
use support::create_workspace;

async fn administrator() -> laravel::Result<User> {
    let admin = User::factory().create().await?;
    db::table("platform_administrators")
        .insert(values! { user_id: admin.id })
        .await?;
    Ok(admin)
}

async fn set(app: &Application, actor: &User, path: &str, state: &str) -> StatusCode {
    app.post(format!("/platform/{path}"))
        .acting_as(actor)
        .json(json!({ "state": state }))
        .await
        .status()
}

async fn ideas(app: &Application, user: &User, workspace: uuid::Uuid) -> StatusCode {
    app.get(format!("/w/{workspace}/ideas")).acting_as(user).await.status()
}

#[laravel::test]
async fn an_administrator_switches_a_product_for_everyone_and_for_one_workspace(
    app: Application,
) -> laravel::Result<()> {
    let admin = administrator().await?;
    let owner = User::factory().create().await?;
    let beta = create_workspace(&app, &owner, "Beta").await?;
    let other = create_workspace(&app, &owner, "Other").await?;
    let exception = format!("workspaces/{beta}/features/ideas");

    assert_eq!(set(&app, &admin, "features/ideas", "disabled").await, StatusCode::OK);
    assert_eq!(ideas(&app, &owner, beta).await, StatusCode::NOT_FOUND);

    assert_eq!(set(&app, &admin, &exception, "enabled").await, StatusCode::OK);
    assert_eq!(ideas(&app, &owner, beta).await, StatusCode::OK);
    assert_eq!(ideas(&app, &owner, other).await, StatusCode::NOT_FOUND);

    // Saying it again changes the value in place.
    assert_eq!(set(&app, &admin, &exception, "disabled").await, StatusCode::OK);
    assert_eq!(set(&app, &admin, "features/ideas", "enabled").await, StatusCode::OK);
    assert_eq!(ideas(&app, &owner, beta).await, StatusCode::NOT_FOUND);
    assert_eq!(ideas(&app, &owner, other).await, StatusCode::OK);

    assert_eq!(set(&app, &admin, &exception, "inherit").await, StatusCode::OK);
    assert_eq!(ideas(&app, &owner, beta).await, StatusCode::OK);
    app.assert_database_count("feature_switches", 1).await;

    for (action, subject) in [
        ("feature.ideas.disabled", None),
        ("feature.ideas.enabled", Some(beta)),
        ("feature.ideas.disabled", Some(beta)),
        ("feature.ideas.enabled", None),
        ("feature.ideas.inherited", Some(beta)),
    ] {
        app.assert_database_has(
            "platform_audit",
            json!({"actor_id": admin.id, "action": action, "subject_id": subject}),
        )
        .await;
    }
    app.assert_database_count("platform_audit", 5).await;
    Ok(())
}

#[laravel::test]
async fn only_administrators_reach_the_switches(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Mine").await?;

    // Owning the workspace is not enough.
    let paths = [
        "features/ideas".to_owned(),
        format!("workspaces/{workspace}/features/ideas"),
    ];
    for path in &paths {
        assert_eq!(set(&app, &owner, path, "disabled").await, StatusCode::FORBIDDEN);
        app.post(format!("/platform/{path}"))
            .json(json!({"state": "disabled"}))
            .await
            .assert_unauthorized();
    }
    app.get("/platform?search=Mine")
        .acting_as(&owner)
        .await
        .assert_forbidden();
    app.assert_database_count("feature_switches", 0).await;
    app.assert_database_count("platform_audit", 0).await;
    Ok(())
}

#[laravel::test]
async fn unknown_features_workspaces_and_states_change_nothing(app: Application) -> laravel::Result<()> {
    let admin = administrator().await?;
    let owner = User::factory().create().await?;
    let archived = create_workspace(&app, &owner, "Archived").await?;
    db::table("workspaces")
        .filter(col("id").eq(archived))
        .update(values! { archived_at: 1_i64 })
        .await?;

    for path in [
        "features/teleport".to_owned(),
        format!("workspaces/{archived}/features/ideas"),
        format!("workspaces/{}/features/ideas", uuid::Uuid::nil()),
    ] {
        assert_eq!(
            set(&app, &admin, &path, "disabled").await,
            StatusCode::NOT_FOUND,
            "{path}"
        );
    }
    assert_eq!(
        set(&app, &admin, "features/ideas", "maybe").await,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    app.assert_database_count("feature_switches", 0).await;
    app.assert_database_count("platform_audit", 0).await;
    Ok(())
}

#[laravel::test]
async fn the_platform_page_lists_the_switches_and_their_exceptions(app: Application) -> laravel::Result<()> {
    let admin = administrator().await?;
    let owner = User::factory().create().await?;
    let on = create_workspace(&app, &owner, "A is on").await?;
    let off = create_workspace(&app, &owner, "B is off").await?;
    create_workspace(&app, &owner, "C follows").await?;
    set(&app, &admin, "features/social", "disabled").await;
    set(&app, &admin, &format!("workspaces/{on}/features/social"), "enabled").await;
    set(&app, &admin, &format!("workspaces/{off}/features/social"), "disabled").await;

    app.get("/platform")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("featureSwitches.features", 5)
        .equals(
            "featureSwitches.features.1",
            json!({"name": "social", "enabled": false, "enabledWorkspaces": 1, "disabledWorkspaces": 1}),
        )
        .equals("featureSwitches.features.0.enabled", true)
        .equals("featureSwitches.exceptionCount", 2)
        .equals(
            "featureSwitches.exceptions",
            json!([
                {"id": on, "name": "A is on", "switches": {"social": true}},
                {"id": off, "name": "B is off", "switches": {"social": false}},
            ]),
        );
    Ok(())
}

#[laravel::test]
async fn workspaces_are_found_by_name_or_id_a_bounded_number_at_a_time(app: Application) -> laravel::Result<()> {
    let admin = administrator().await?;
    let owner = User::factory().create().await?;
    let target = create_workspace(&app, &owner, "100% Coffee").await?;
    for number in 0..21 {
        db::table("workspaces")
            .insert(values! { name: format!("Tea {number:02}") })
            .await?;
    }
    db::table("workspaces")
        .insert(values! { name: "Tea archived", archived_at: 1_i64 })
        .await?;

    let search = async |text: &str| {
        app.get(format!("/platform?search={text}"))
            .acting_as(&admin)
            .await
            .assert_inertia()
            .prop("workspaceSearch.workspaces")
            .and_then(|found| found.as_array().cloned())
            .expect("workspaces")
    };
    app.get("/platform")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("workspaceSearch", serde_json::Value::Null);
    let found = search("coffee").await;
    assert_eq!(found, [json!({"id": target, "name": "100% Coffee", "switches": {}})]);
    assert_eq!(search(&target.to_string()).await.len(), 1);
    // A wildcard is text like any other.
    assert_eq!(search("%25").await.len(), 1);
    assert_eq!(search("nothing").await.len(), 0);

    let tea = search("tea").await;
    assert_eq!(tea.len(), 20);
    assert_eq!(
        (&tea[0]["name"], &tea[19]["name"]),
        (&json!("Tea 00"), &json!("Tea 19"))
    );

    let long = "x".repeat(201);
    app.get(format!("/platform?search={long}"))
        .acting_as(&admin)
        .await
        .assert_status(422);
    Ok(())
}
