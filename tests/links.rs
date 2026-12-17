use app::models::User;
use laravel::{
    db::{self, col},
    testing::prelude::*,
};

#[laravel::test]
async fn management_requires_membership_and_checks_conflicts(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Links studio"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Links studio"))
        .value::<u64>("id")
        .await?
        .unwrap();
    let path = format!("/w/{workspace}/links");
    app.get(&path).await.assert_redirect();
    app.get(&path).acting_as(&stranger).await.assert_not_found();
    app.post(&path)
        .acting_as(&stranger)
        .json(json!({"slug":"private","destination":"https://example.com"}))
        .await
        .assert_not_found();
    for invalid in ["javascript:alert(1)", "https://user:pass@example.com", "not-a-url"] {
        app.post(&path)
            .acting_as(&owner)
            .json(json!({"slug":"my-link","destination":invalid}))
            .await
            .assert_status(422);
    }
    let body = json!({"slug":"my-link","destination":"https://example.com/path?x=1"});
    app.post(&path).acting_as(&owner).json(body.clone()).await.assert_ok();
    app.post(&path).acting_as(&owner).json(body).await.assert_status(409);
    let id = db::table("short_links")
        .filter(col("slug").eq("my-link"))
        .value::<u64>("id")
        .await?
        .unwrap();
    let item = format!("{path}/{id}");
    app.post(&item)
        .acting_as(&owner)
        .json(json!({"action":"archive","revision":1}))
        .await
        .assert_ok();
    app.post(&item)
        .acting_as(&owner)
        .json(json!({"action":"restore","revision":1}))
        .await
        .assert_status(409);
    app.assert_database_has("short_links", json!({"id":id,"archived":true}))
        .await;
    Ok(())
}
