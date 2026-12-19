use app::models::User;
use laravel::{
    db::{self, col},
    testing::prelude::*,
};

#[laravel::test]
async fn waitlist_requires_consent_and_preserves_original_choice(app: Application) -> laravel::Result<()> {
    let path = "/api/waitlists/profile-tailors-launch/entries";
    app.post(path)
        .json(json!({"email":"bad","locale":"en","consent":{"earlyAccess":true,"marketing":false}}))
        .await
        .assert_status(422);
    app.post(path)
        .json(json!({"email":"p@example.test","locale":"en","consent":{"earlyAccess":false,"marketing":false}}))
        .await
        .assert_status(422);
    app.post(path)
        .json(json!({"email":"  P@example.test ","locale":"es","consent":{"earlyAccess":true,"marketing":false}}))
        .await
        .assert_ok();
    app.post(path)
        .json(json!({"email":"p@example.test","locale":"en","consent":{"earlyAccess":true,"marketing":true}}))
        .await
        .assert_ok();
    app.assert_database_count("waitlist_entries", 1).await;
    app.assert_database_has(
        "waitlist_entries",
        json!({"email":"p@example.test","locale":"es","marketing_consent":false}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn platform_access_requires_verified_administrator_and_audits_changes(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let other = User::factory().create().await?;
    app.get("/platform").await.assert_redirect();
    app.get("/platform").acting_as(&other).await.assert_status(403);
    app.post("/platform/waitlist/1")
        .acting_as(&other)
        .json(json!({"action":"delete"}))
        .await
        .assert_status(403);
    db::transaction(async move |tx|{
        tx.query("INSERT INTO platform_administrators(user_id) VALUES($1)").bind(admin.id).statement().await?;
        tx.query("INSERT INTO waitlist_entries(email,locale,marketing_consent,consented_at,consent_version) VALUES('private@example.test','en',false,1,'1')").statement().await?;
        Ok(())
    }).await?;
    let id = db::table("waitlist_entries")
        .filter(col("email").eq("private@example.test"))
        .value::<u64>("id")
        .await?
        .unwrap();
    app.get("/platform")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("PlatformAdmin");
    app.post(format!("/platform/waitlist/{id}"))
        .acting_as(&admin)
        .json(json!({"action":"invited"}))
        .await
        .assert_ok();
    app.assert_database_has(
        "platform_audit",
        json!({"actor_id":admin.id,"action":"waitlist.invited","subject_id":id}),
    )
    .await;
    app.post(format!("/platform/waitlist/{id}"))
        .acting_as(&admin)
        .json(json!({"action":"delete"}))
        .await
        .assert_ok();
    app.assert_database_missing("waitlist_entries", json!({"id":id})).await;
    Ok(())
}
