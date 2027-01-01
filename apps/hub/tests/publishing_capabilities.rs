mod support;

use app::models::User;
use laravel::testing::prelude::*;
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
    let posts = format!("/w/{workspace}/publishing/posts?network=threads");
    // Each emoji is one Unicode scalar value but two UTF-16 code units.
    let at_limit = "😀".repeat(500);
    let over_limit = "😀".repeat(501);

    app.post(&posts)
        .acting_as(&owner)
        .json(json!({"request_key":"at-limit","action":"save","body":at_limit}))
        .await
        .assert_ok();
    app.post(&posts)
        .acting_as(&owner)
        .json(json!({"request_key":"over-limit","action":"save","body":over_limit}))
        .await
        .assert_status(422);
    app.assert_database_count("posts", 1).await;
    Ok(())
}
