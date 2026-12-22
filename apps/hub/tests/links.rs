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
        .value::<uuid::Uuid>("id")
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
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let destination = app::links::application::resolve(
        &app::links::infrastructure::PostgresLinkStore,
        "my-link",
        laravel::now().timestamp().as_second(),
    )
    .await?;
    assert_eq!(destination.as_deref(), Some("https://example.com/path?x=1"));
    app.assert_database_has("short_links", json!({"id":id,"clicks":1}))
        .await;
    let item = format!("{path}/{id}");
    app.post(&item)
        .acting_as(&owner)
        .json(json!({"destination":"https://example.org/updated","revision":1}))
        .await
        .assert_ok();
    app.assert_database_has(
        "short_links",
        json!({"id":id,"destination":"https://example.org/updated","revision":2}),
    )
    .await;
    let destination = app::links::application::resolve(
        &app::links::infrastructure::PostgresLinkStore,
        "my-link",
        laravel::now().timestamp().as_second(),
    )
    .await?;
    assert_eq!(destination.as_deref(), Some("https://example.org/updated"));
    app.assert_database_has("short_links", json!({"id":id,"clicks":2}))
        .await;
    app.post(&item)
        .acting_as(&owner)
        .json(json!({"action":"archive","revision":2}))
        .await
        .assert_ok();
    app.post(&item)
        .acting_as(&owner)
        .json(json!({"action":"restore","revision":2}))
        .await
        .assert_status(409);
    app.assert_database_has("short_links", json!({"id":id,"archived":true}))
        .await;
    let destination = app::links::application::resolve(
        &app::links::infrastructure::PostgresLinkStore,
        "my-link",
        laravel::now().timestamp().as_second(),
    )
    .await?;
    assert_eq!(destination, None);
    Ok(())
}
