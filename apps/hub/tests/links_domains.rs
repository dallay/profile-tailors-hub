use app::links::domains::TxtResolver;
use app::models::User;
use laravel::{
    db::{self, col},
    testing::prelude::*,
};
use std::future::Future;

struct StaticTxtResolver(Vec<String>);

impl TxtResolver for StaticTxtResolver {
    fn lookup_txt<'a>(&'a self, _name: &'a str) -> impl Future<Output = Vec<String>> + Send + 'a {
        std::future::ready(self.0.clone())
    }
}

#[laravel::test]
async fn links_workspace_owner_can_register_a_custom_domain_for_txt_verification(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Custom link domain"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Custom link domain"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("link workspace");
    app.post(format!("/w/{workspace}/links"))
        .acting_as(&owner)
        .json(json!({
            "slug":"workspace-domain-link",
            "destination":"https://destination.example.test",
            "action":"save"
        }))
        .await
        .assert_ok();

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
        .expect("custom domain");
    assert_eq!(
        db::table("link_domains")
            .filter(col("id").eq(domain))
            .value::<String>("status")
            .await?
            .as_deref(),
        Some("pending"),
    );
    assert_eq!(
        db::table("link_domains")
            .filter(col("id").eq(domain))
            .value::<String>("verification_host")
            .await?
            .as_deref(),
        Some("_profiletailors-verification.go.example.test"),
    );
    let verification_token = db::table("link_domains")
        .filter(col("id").eq(domain))
        .value::<String>("verification_token")
        .await?
        .expect("verification token");
    assert!(!verification_token.is_empty());
    assert_eq!(
        links_core::application::resolve_for_host(
            &links_core::infrastructure::PostgresLinkStore,
            "go.example.test",
            "workspace-domain-link",
            laravel::now().timestamp().as_second(),
        )
        .await?,
        None,
    );
    let wrong = StaticTxtResolver(vec!["profiletailors-link-domain=wrong".to_owned()]);
    assert!(!app::links::domains::verify_with(&wrong, workspace, owner.id, domain).await?);
    assert_eq!(
        db::table("link_domains")
            .filter(col("id").eq(domain))
            .value::<String>("status")
            .await?
            .as_deref(),
        Some("pending"),
    );
    let correct = StaticTxtResolver(vec![format!("profiletailors-link-domain={verification_token}")]);
    assert!(app::links::domains::verify_with(&correct, workspace, owner.id, domain).await?);
    assert_eq!(
        db::table("link_domains")
            .filter(col("id").eq(domain))
            .value::<String>("status")
            .await?
            .as_deref(),
        Some("verified"),
    );
    assert_eq!(
        app::links::application::resolve_for_host(
            &app::links::infrastructure::PostgresLinkStore,
            "GO.EXAMPLE.TEST:443",
            "workspace-domain-link",
            laravel::now().timestamp().as_second(),
        )
        .await?,
        Some("https://destination.example.test/".to_owned()),
    );
    Ok(())
}
