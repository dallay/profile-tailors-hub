mod support;

use app::models::User;
use laravel::{
    db::{self, col},
    testing::prelude::*,
};
use support::create_workspace;

#[laravel::test]
async fn publishing_page_describes_what_the_selected_network_accepts(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Capability workspace").await?;
    let root = format!("/w/{workspace}/publishing");

    app.get(format!("{root}?network=linkedin"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals(
            "capabilities",
            json!({
                "network":"linkedin",
                "maxCharacters":3000,
                "characterCount":"unicode_scalar_values",
                "maxMedia":20,
                "maxThreadItems":1,
                "mediaTypes":["image/jpeg","image/png"],
                "maxMediaBytes":5_242_880,
                "maxMediaPixels":4096
            }),
        );
    app.get(format!("{root}?network=threads"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("capabilities.network", "threads")
        .equals("capabilities.maxCharacters", 500)
        .equals("capabilities.maxMedia", 20)
        .equals("capabilities.maxThreadItems", 20);
    Ok(())
}

#[laravel::test]
async fn post_length_is_counted_the_way_the_capability_says(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Character count workspace").await?;
    app.post(format!("/w/{workspace}/publishing/connect?network=threads"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(format!("/w/{workspace}/publishing/schedule?network=threads"))
        .acting_as(&owner)
        .form([
            ("time_zone", "UTC"),
            ("enabled", "true"),
            ("slots[0][weekday]", "1"),
            ("slots[0][local_time]", "09:00"),
            ("slots[1][weekday]", "3"),
            ("slots[1][local_time]", "14:00"),
            ("slots[2][weekday]", "5"),
            ("slots[2][local_time]", "17:00"),
        ])
        .await
        .assert_redirect();

    let posts = format!("/w/{workspace}/publishing/posts?network=threads");
    // Each emoji is one Unicode scalar value but two UTF-16 code units.
    let at_limit = "😀".repeat(500);
    let over_limit = "😀".repeat(501);
    let over_storage_ceiling = "a".repeat(20_001);

    // Saving drafts permits text above a stricter channel limit up to the shared storage ceiling.
    app.post(&posts)
        .acting_as(&owner)
        .json(json!({"request_key":"at-limit","action":"save","body":at_limit}))
        .await
        .assert_ok();
    let over_draft = app
        .post(&posts)
        .acting_as(&owner)
        .json(json!({"request_key":"over-limit","action":"save","body":over_limit}))
        .await;
    over_draft.assert_ok();
    let over_id: uuid::Uuid = over_draft.json()["id"]
        .as_str()
        .expect("saved draft id")
        .parse()
        .expect("valid uuid");

    // Empty drafts and drafts exceeding the shared storage ceiling are still rejected.
    app.post(&posts)
        .acting_as(&owner)
        .json(json!({"request_key":"empty-draft","action":"save","body":"   "}))
        .await
        .assert_status(422);
    app.post(&posts)
        .acting_as(&owner)
        .json(json!({"request_key":"huge-draft","action":"save","body":over_storage_ceiling}))
        .await
        .assert_status(422);

    // Updating an existing over-limit draft via save succeeds, while publish/queue/schedule return 422.
    let rev = db::table("posts")
        .filter(col("id").eq(over_id))
        .value::<i64>("revision")
        .await?
        .expect("saved draft revision");
    app.post(&posts)
        .acting_as(&owner)
        .json(json!({
            "action": "save",
            "id": over_id,
            "revision": rev,
            "body": "😀".repeat(600),
        }))
        .await
        .assert_ok();

    let updated_rev = db::table("posts")
        .filter(col("id").eq(over_id))
        .value::<i64>("revision")
        .await?
        .expect("updated draft revision");
    let due = laravel::now().timestamp().as_second() + 600;
    for (action, extra_due) in [("publish", None), ("queue", None), ("schedule", Some(due))] {
        let mut payload = json!({
            "action": action,
            "id": over_id,
            "revision": updated_rev,
            "body": "😀".repeat(600),
            "driver": "simulated",
            "expected_delivery_target": "simulated",
            "zone": "UTC",
        });
        if let Some(ts) = extra_due {
            payload["due"] = json!(ts);
        }
        app.post(&posts)
            .acting_as(&owner)
            .json(payload)
            .await
            .assert_status(422);
    }

    // Delivering at the exact 500 Unicode scalar value limit succeeds.
    app.post(&posts)
        .acting_as(&owner)
        .json(json!({
            "request_key": "publish-at-limit",
            "action": "publish",
            "body": at_limit,
            "driver": "simulated",
            "expected_delivery_target": "simulated",
            "zone": "UTC",
        }))
        .await
        .assert_ok();

    app.assert_database_count("posts", 3).await;
    Ok(())
}
