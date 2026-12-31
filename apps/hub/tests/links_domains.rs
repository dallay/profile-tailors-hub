use app::links::domains::TxtResolver;
use app::models::User;
use laravel::{
    db::{self, col},
    testing::prelude::*,
};
use std::{future::Future, sync::Arc};
use tokio::sync::Barrier;

struct StaticTxtResolver(Vec<String>);

impl TxtResolver for StaticTxtResolver {
    fn lookup_txt<'a>(&'a self, _name: &'a str) -> impl Future<Output = Vec<String>> + Send + 'a {
        std::future::ready(self.0.clone())
    }
}

struct BarrierTxtResolver {
    records: Vec<String>,
    barrier: Arc<Barrier>,
}

impl TxtResolver for BarrierTxtResolver {
    async fn lookup_txt(&self, _name: &str) -> Vec<String> {
        self.barrier.wait().await;
        self.records.clone()
    }
}

async fn create_workspace(app: &Application, owner: &User, name: &str) -> laravel::Result<uuid::Uuid> {
    app.post("/workspaces")
        .acting_as(owner)
        .json(json!({"name": name}))
        .await
        .assert_ok();
    db::table("workspaces")
        .filter(col("name").eq(name))
        .value::<uuid::Uuid>("id")
        .await?
        .ok_or_else(|| laravel::Error::msg("workspace not created"))
}

fn assert_conflict(error: laravel::Error) {
    assert_eq!(error.status(), 409, "expected HTTP 409 conflict, got: {error:?}");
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

#[laravel::test]
async fn pending_domain_claim_in_one_workspace_does_not_block_another_workspace_from_creating_or_verifying(
    app: Application,
) -> laravel::Result<()> {
    let owner_a = User::factory().create().await?;
    let owner_b = User::factory().create().await?;
    let owner_c = User::factory().create().await?;
    let workspace_a = create_workspace(&app, &owner_a, "Pending Claim A").await?;
    let workspace_b = create_workspace(&app, &owner_b, "Verified Owner B").await?;
    let workspace_c = create_workspace(&app, &owner_c, "Late Challenger C").await?;

    // Workspace A creates a pending claim; duplicate in the same workspace still returns 409.
    app.post(format!("/w/{workspace_a}/links/domains"))
        .acting_as(&owner_a)
        .json(json!({"name": "shared.example.test"}))
        .await
        .assert_ok();
    app.post(format!("/w/{workspace_a}/links/domains"))
        .acting_as(&owner_a)
        .json(json!({"name": "shared.example.test"}))
        .await
        .assert_status(409);

    // Workspace B is not blocked by Workspace A's pending claim.
    app.post(format!("/w/{workspace_b}/links/domains"))
        .acting_as(&owner_b)
        .json(json!({"name": "shared.example.test"}))
        .await
        .assert_ok();
    let domain_a = db::table("link_domains")
        .filter(col("workspace_id").eq(workspace_a))
        .filter(col("domain_name").eq("shared.example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("workspace A domain");
    let domain_b = db::table("link_domains")
        .filter(col("workspace_id").eq(workspace_b))
        .filter(col("domain_name").eq("shared.example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("workspace B domain");
    let token_b = db::table("link_domains")
        .filter(col("id").eq(domain_b))
        .value::<String>("verification_token")
        .await?
        .expect("workspace B token");

    // Workspace B verifies DNS TXT ownership; competing pending claim in Workspace A is deleted.
    let resolver_b = StaticTxtResolver(vec![format!("profiletailors-link-domain={token_b}")]);
    assert!(app::links::domains::verify_with(&resolver_b, workspace_b, owner_b.id, domain_b).await?);
    assert_eq!(
        db::table("link_domains")
            .filter(col("id").eq(domain_b))
            .value::<String>("status")
            .await?
            .as_deref(),
        Some("verified"),
    );
    assert_eq!(
        db::table("link_domains")
            .filter(col("id").eq(domain_a))
            .value::<uuid::Uuid>("id")
            .await?,
        None,
        "competing pending row in another workspace must be deleted on verification",
    );

    // Workspace C can still create a workspace-scoped pending row without leaking 409 on create.
    app.post(format!("/w/{workspace_c}/links/domains"))
        .acting_as(&owner_c)
        .json(json!({"name": "shared.example.test"}))
        .await
        .assert_ok();
    let domain_c = db::table("link_domains")
        .filter(col("workspace_id").eq(workspace_c))
        .filter(col("domain_name").eq("shared.example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("workspace C domain");
    let token_c = db::table("link_domains")
        .filter(col("id").eq(domain_c))
        .value::<String>("verification_token")
        .await?
        .expect("workspace C token");

    // Without DNS proof, verify_with returns Ok(false) rather than leaking 409.
    let wrong_c = StaticTxtResolver(vec!["profiletailors-link-domain=wrong".to_owned()]);
    assert!(!app::links::domains::verify_with(&wrong_c, workspace_c, owner_c.id, domain_c).await?);

    // Even with DNS TXT proof, verifying a domain already verified by Workspace B returns 409.
    let resolver_c = StaticTxtResolver(vec![format!("profiletailors-link-domain={token_c}")]);
    let conflict = app::links::domains::verify_with(&resolver_c, workspace_c, owner_c.id, domain_c)
        .await
        .expect_err("second workspace must not verify an already-verified domain");
    assert_conflict(conflict);
    assert_eq!(
        db::table("link_domains")
            .filter(col("id").eq(domain_c))
            .value::<String>("status")
            .await?
            .as_deref(),
        Some("pending"),
    );
    Ok(())
}

#[laravel::test]
async fn partial_unique_index_rejects_second_verified_row_for_same_domain(app: Application) -> laravel::Result<()> {
    let owner_a = User::factory().create().await?;
    let owner_b = User::factory().create().await?;
    let workspace_a = create_workspace(&app, &owner_a, "Index Owner A").await?;
    let workspace_b = create_workspace(&app, &owner_b, "Index Owner B").await?;

    app.post(format!("/w/{workspace_a}/links/domains"))
        .acting_as(&owner_a)
        .json(json!({"name": "indexed.example.test"}))
        .await
        .assert_ok();
    app.post(format!("/w/{workspace_b}/links/domains"))
        .acting_as(&owner_b)
        .json(json!({"name": "indexed.example.test"}))
        .await
        .assert_ok();

    let domain_a = db::table("link_domains")
        .filter(col("workspace_id").eq(workspace_a))
        .filter(col("domain_name").eq("indexed.example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("domain A");
    let domain_b = db::table("link_domains")
        .filter(col("workspace_id").eq(workspace_b))
        .filter(col("domain_name").eq("indexed.example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("domain B");

    db::transaction(async move |tx| {
        tx.query("UPDATE link_domains SET status='verified',verified_at=1 WHERE id=$1")
            .bind(domain_a)
            .statement()
            .await
    })
    .await?;

    let error = db::transaction(async move |tx| {
        tx.query("UPDATE link_domains SET status='verified',verified_at=1 WHERE id=$1")
            .bind(domain_b)
            .statement()
            .await
    })
    .await
    .expect_err("partial unique index must reject a second verified row for the same domain");
    let code = match error.downcast_ref::<db::DatabaseError>() {
        Some(db::DatabaseError::Database(server)) => server.code.as_deref(),
        _ => None,
    };
    assert_eq!(code, Some("23505"), "expected SQLSTATE 23505, got: {error:?}");
    Ok(())
}

#[laravel::test]
async fn concurrent_verifications_for_same_domain_yield_single_winner_and_409_conflict(
    app: Application,
) -> laravel::Result<()> {
    let owner_a = User::factory().create().await?;
    let owner_b = User::factory().create().await?;
    let workspace_a = create_workspace(&app, &owner_a, "Race Owner A").await?;
    let workspace_b = create_workspace(&app, &owner_b, "Race Owner B").await?;

    app.post(format!("/w/{workspace_a}/links/domains"))
        .acting_as(&owner_a)
        .json(json!({"name": "race.example.test"}))
        .await
        .assert_ok();
    app.post(format!("/w/{workspace_b}/links/domains"))
        .acting_as(&owner_b)
        .json(json!({"name": "race.example.test"}))
        .await
        .assert_ok();

    let domain_a = db::table("link_domains")
        .filter(col("workspace_id").eq(workspace_a))
        .filter(col("domain_name").eq("race.example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("domain A");
    let domain_b = db::table("link_domains")
        .filter(col("workspace_id").eq(workspace_b))
        .filter(col("domain_name").eq("race.example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("domain B");
    let token_a = db::table("link_domains")
        .filter(col("id").eq(domain_a))
        .value::<String>("verification_token")
        .await?
        .expect("token A");
    let token_b = db::table("link_domains")
        .filter(col("id").eq(domain_b))
        .value::<String>("verification_token")
        .await?
        .expect("token B");

    let barrier = Arc::new(Barrier::new(2));
    let resolver_a = BarrierTxtResolver {
        records: vec![format!("profiletailors-link-domain={token_a}")],
        barrier: Arc::clone(&barrier),
    };
    let resolver_b = BarrierTxtResolver {
        records: vec![format!("profiletailors-link-domain={token_b}")],
        barrier,
    };

    let (result_a, result_b) = tokio::join!(
        app::links::domains::verify_with(&resolver_a, workspace_a, owner_a.id, domain_a),
        app::links::domains::verify_with(&resolver_b, workspace_b, owner_b.id, domain_b),
    );

    match (result_a, result_b) {
        (Ok(true), Err(conflict)) | (Err(conflict), Ok(true)) => assert_conflict(conflict),
        other => panic!("expected one winner and one 409 conflict, got: {other:?}"),
    }

    let verified_count =
        db::query!("SELECT count(*) FROM link_domains WHERE domain_name='race.example.test' AND status='verified'")
            .scalar::<i64>()
            .await?;
    let total_count = db::query!("SELECT count(*) FROM link_domains WHERE domain_name='race.example.test'")
        .scalar::<i64>()
        .await?;
    assert_eq!(verified_count, Some(1));
    assert_eq!(total_count, Some(1));
    Ok(())
}

#[laravel::test]
async fn link_domain_creation_is_throttled(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Throttle Links").await?;

    for idx in 0..10 {
        app.post(format!("/w/{workspace}/links/domains"))
            .acting_as(&owner)
            .json(json!({"name": format!("d{idx}.example.test")}))
            .await
            .assert_ok();
    }
    app.post(format!("/w/{workspace}/links/domains"))
        .acting_as(&owner)
        .json(json!({"name": "d10.example.test"}))
        .await
        .assert_status(429);
    Ok(())
}
