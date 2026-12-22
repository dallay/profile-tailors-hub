use app::models::User;
use laravel::{
    db::{self, col},
    testing::prelude::*,
};

#[laravel::test]
async fn links_collections_group_links_and_removing_a_collection_keeps_links_active(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Link collections"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Link collections"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("link workspace");

    app.post(format!("/w/{workspace}/links/collections"))
        .acting_as(&owner)
        .json(json!({"name":"Newsletter"}))
        .await
        .assert_ok();
    let collection = db::table("link_collections")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("link collection");
    app.post(format!("/w/{workspace}/links"))
        .acting_as(&owner)
        .json(json!({
            "slug":"newsletter-link",
            "destination":"https://example.test/newsletter",
            "action":"save",
            "collection_id":collection
        }))
        .await
        .assert_ok();
    app.get(format!("/w/{workspace}/links?view=collections"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Links")
        .has_count("collections", 1)
        .equals("collections.0.linkCount", 1)
        .equals("links.0.collection_name", "Newsletter");

    app.post(format!("/w/{workspace}/links/collections/{collection}/delete"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    let link = db::table("short_links")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("slug").eq("newsletter-link"));
    assert_eq!(link.value::<bool>("archived").await?, Some(false));
    assert_eq!(link.value::<uuid::Uuid>("collection_id").await?, None);
    Ok(())
}

#[laravel::test]
async fn links_workspace_preferences_use_only_a_verified_domain_from_the_same_workspace(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Link preferences"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Link preferences"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("link workspace");
    app.get(format!("/w/{workspace}/links"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Links");
    app.post(format!("/w/{workspace}/links/domains"))
        .acting_as(&owner)
        .json(json!({"name":"go.example.test"}))
        .await
        .assert_ok();
    let domain = db::table("link_domains")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("domain_name").eq("go.example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("workspace custom domain");
    db::transaction(async move |tx| {
        tx.query("UPDATE link_domains SET status='verified' WHERE id=$1")
            .bind(domain)
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    app.post(format!("/w/{workspace}/links/preferences"))
        .acting_as(&owner)
        .json(json!({"default_domain_id":domain}))
        .await
        .assert_ok();
    app.get(format!("/w/{workspace}/links?view=preferences"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("defaultDomainId", domain)
        .equals("publicUrl", "https://go.example.test");
    Ok(())
}

#[laravel::test]
async fn links_analytics_aggregates_clicks_recorded_by_the_redirect_resolver(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Link analytics"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Link analytics"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("link workspace");
    app.post(format!("/w/{workspace}/links"))
        .acting_as(&owner)
        .json(json!({
            "slug":"measured-link",
            "destination":"https://analytics.example.test",
            "action":"save"
        }))
        .await
        .assert_ok();
    assert_eq!(
        links_core::application::resolve(
            &app::links::infrastructure::PostgresLinkStore,
            "measured-link",
            laravel::now().timestamp().as_second(),
        )
        .await?,
        Some("https://analytics.example.test/".to_owned()),
    );
    app.get(format!("/w/{workspace}/links?view=analytics"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Links")
        .equals("analytics.totalClicks", 1)
        .equals("analytics.activeLinks", 1)
        .equals("topLinks.0.slug", "measured-link")
        .equals("topLinks.0.clicks", 1);
    Ok(())
}
