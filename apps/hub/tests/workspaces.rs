use app::models::User;
use laravel::db::{self, col};
use laravel::testing::prelude::*;

#[laravel::test]
async fn workspace_access_is_scoped_and_archive_is_recoverable(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;

    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Recovery fixture"}))
        .await
        .assert_ok();
    let workspace_id = db::table("workspaces")
        .filter(col("name").eq("Recovery fixture"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("created workspace");
    let url = format!("/workspaces/{workspace_id}");
    let action = format!("{url}/actions");
    app.get(&url).acting_as(&stranger).await.assert_not_found();
    app.post(format!("{url}/select"))
        .acting_as(&stranger)
        .json(json!({}))
        .await
        .assert_not_found();
    app.post(&action)
        .acting_as(&stranger)
        .json(json!({"action":"rename","name":"wrong"}))
        .await
        .assert_not_found();

    app.post(&action)
        .acting_as(&owner)
        .json(json!({"action":"leave"}))
        .await
        .assert_ok();
    app.get(&url).acting_as(&owner).await.assert_not_found();
    app.post(&action)
        .acting_as(&stranger)
        .json(json!({"action":"restore"}))
        .await
        .assert_not_found();
    app.post(&action)
        .acting_as(&owner)
        .json(json!({"action":"restore"}))
        .await
        .assert_ok();
    app.assert_database_has(
        "workspace_memberships",
        json!({"workspace_id":workspace_id,"user_id":owner.id,"role":"owner"}),
    )
    .await;
    assert_eq!(db::table("outbox_events").count().await?, 3);
    Ok(())
}

#[laravel::test]
async fn workspace_settings_selects_the_workspace_in_its_route(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    for name in ["First settings space", "Second settings space"] {
        app.post("/workspaces")
            .acting_as(&owner)
            .json(json!({"name":name}))
            .await
            .assert_ok();
    }
    let first_workspace = db::table("workspaces")
        .filter(col("name").eq("First settings space"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("first workspace");
    let second_workspace = db::table("workspaces")
        .filter(col("name").eq("Second settings space"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("second workspace");

    app.post(format!("/workspaces/{first_workspace}/select"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();

    app.get(format!("/workspaces/{second_workspace}"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Workspaces/Settings")
        .equals("workspace.id", second_workspace)
        .equals("activeWorkspace.id", second_workspace);
    Ok(())
}

#[laravel::test]
async fn invitation_is_email_bound_and_single_use(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let recipient = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let pending = User::factory().unverified().create().await?;
    app.post("/workspaces")
        .acting_as(&pending)
        .json(json!({"name":"Pending account"}))
        .await
        .assert_status(403);
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Invitation fixture"}))
        .await
        .assert_ok();
    let id = db::table("workspaces")
        .filter(col("name").eq("Invitation fixture"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("created workspace");
    let issued = app
        .post(format!("/workspaces/{id}/invitations"))
        .acting_as(&owner)
        .json(json!({"email": recipient.email}))
        .await;
    issued.assert_ok();
    let json = issued.json();
    let token = json["path"]
        .as_str()
        .expect("link")
        .split_once("#invite=")
        .expect("fragment")
        .1;
    let accept = "/workspaces/invitations/accept";
    app.post(accept)
        .acting_as(&stranger)
        .json(json!({"token":token}))
        .await
        .assert_not_found();
    app.post(accept)
        .acting_as(&recipient)
        .json(json!({"token":token}))
        .await
        .assert_ok();
    app.post(accept)
        .acting_as(&recipient)
        .json(json!({"token":token}))
        .await
        .assert_not_found();
    app.assert_database_has(
        "workspace_memberships",
        json!({"workspace_id":id,"user_id":recipient.id,"role":"member"}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn expired_pending_invitation_can_be_revoked_over_http(app: Application) -> laravel::Result<()> {
    use laravel::db::values;

    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Expired invitation fixture"}))
        .await
        .assert_ok();
    let workspace_id = db::table("workspaces")
        .filter(col("name").eq("Expired invitation fixture"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("created workspace");

    app.post(format!("/workspaces/{workspace_id}/invitations"))
        .acting_as(&owner)
        .json(json!({"email":"expired@example.test"}))
        .await
        .assert_ok();
    let invitation_id = db::table("workspace_invitations")
        .filter(col("workspace_id").eq(workspace_id))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("created invitation");
    db::table("workspace_invitations")
        .filter(col("id").eq(invitation_id))
        .update(values! { expires_at: 1 })
        .await?;

    app.post(format!("/workspaces/{workspace_id}/actions"))
        .acting_as(&owner)
        .json(json!({"action":"revoke","invitation_id":invitation_id}))
        .await
        .assert_ok();

    app.assert_database_has("workspace_invitations", json!({"id":invitation_id,"state":"revoked"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn workspace_deletion_requires_the_current_password(app: Application) -> laravel::Result<()> {
    use laravel::db::values;
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Deletion fixture"}))
        .await
        .assert_ok();
    let workspace_id = db::table("workspaces")
        .filter(col("name").eq("Deletion fixture"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("created workspace");
    let hash = laravel::hash::make("new-correct-password").await?;
    db::table("users")
        .filter(col("id").eq(owner.id))
        .update(values! { password: hash.as_str() })
        .await?;
    let path = format!("/workspaces/{workspace_id}/actions");
    app.post(&path)
        .acting_as(&owner)
        .json(json!({"action":"delete","password":"password"}))
        .await
        .assert_status(403);
    app.get(format!("/workspaces/{workspace_id}"))
        .acting_as(&owner)
        .await
        .assert_ok();
    app.post(&path)
        .acting_as(&owner)
        .json(json!({"action":"delete","password":"new-correct-password"}))
        .await
        .assert_ok();
    app.get(format!("/workspaces/{workspace_id}"))
        .acting_as(&owner)
        .await
        .assert_not_found();
    Ok(())
}
