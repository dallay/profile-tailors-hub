use app::{
    models::User,
    newsletters::{
        infrastructure::operations::PostgresOperations,
        operations::{OperationsReader, monitor_dispatch},
    },
    routes::web::urls,
};
use laravel::{
    db::{self, col},
    testing::prelude::*,
};

#[laravel::test]
async fn newsletter_campaign_workspace_index_matches_list_order(_app: Application) -> laravel::Result<()> {
    let definition = db::table("pg_indexes")
        .filter(col("indexname").eq("newsletter_campaigns_workspace_id_id_desc"))
        .value::<String>("indexdef")
        .await?
        .unwrap();
    assert!(definition.contains("(workspace_id, id DESC)"));
    Ok(())
}

#[laravel::test]
async fn operations_dashboard_is_admin_only_and_shows_aggregates_without_subscriber_data(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let member = User::factory().create().await?;
    app.get(urls::platform()?).await.assert_redirect();
    app.get(urls::platform()?).acting_as(&member).await.assert_status(403);
    app.post(urls::create_workspace()?)
        .acting_as(&member)
        .json(json!({"name":"Operational test"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Operational test"))
        .value::<u64>("id")
        .await?
        .unwrap();
    for i in 0..6 {
        app.post(urls::newsletter_subscribers(workspace)?)
            .acting_as(&member)
            .form([
                ("email", format!("person{i}@example.test")),
                ("consent_source", "form".to_owned()),
                ("confirmed", "true".to_owned()),
            ])
            .await
            .assert_redirect();
    }
    app.post(urls::newsletter_campaigns(workspace)?)
        .acting_as(&member)
        .form([("subject", "Hello"), ("body", "Body")])
        .await
        .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<u64>("id")
        .await?
        .unwrap();
    app.post(urls::newsletter_campaign_send(workspace, campaign)?)
        .acting_as(&member)
        .form([("revision", "1")])
        .await
        .assert_redirect();
    let now = laravel::now().timestamp().as_second();
    db::transaction(async move |tx| {
        tx.query("INSERT INTO platform_administrators(user_id) VALUES($1)").bind(admin.id).statement().await?;
        tx.query("UPDATE newsletter_deliveries d SET state=CASE s.email WHEN 'person0@example.test' THEN 'pending' WHEN 'person1@example.test' THEN 'sending' WHEN 'person2@example.test' THEN 'uncertain' WHEN 'person3@example.test' THEN 'failed' WHEN 'person4@example.test' THEN 'suppressed' ELSE 'sent' END, claimed_at=$1,reconciliation_ambiguous=(s.email='person2@example.test') FROM newsletter_subscribers s WHERE d.subscriber_id=s.id AND d.campaign_id=$2").bind(now-600).bind(campaign).statement().await?;
        Ok(())
    }).await?;
    let monitor = PostgresOperations;
    let result: Result<(), &str> = monitor_dispatch(&monitor, async { Err("failed") }, || now - 20).await;
    assert_eq!(result, Err("failed"));
    monitor_dispatch(&monitor, async { Ok::<(), &str>(()) }, || now - 10)
        .await
        .unwrap();
    let response = app.get(urls::platform()?).acting_as(&admin).await;
    let page = response.assert_inertia();
    page.component("PlatformAdmin");
    let health = page.prop("deliveryHealth").unwrap();
    assert_eq!(health["pending"], 1);
    assert_eq!(health["sending"], 1);
    assert_eq!(health["stale_sending"], 1);
    assert_eq!(health["uncertain"], 1);
    assert_eq!(health["ambiguous"], 1);
    assert_eq!(health["failed"], 1);
    assert_eq!(health["suppressed"], 1);
    assert_eq!(health["oldest_uncertain_claimed_at"], now - 600);
    assert_eq!(health["last_started_at"], now - 10);
    assert_eq!(health["last_succeeded_at"], now - 10);
    assert_eq!(health["last_failed_at"], now - 20);
    assert!(!health.to_string().contains("example.test"));
    let keys = health
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        keys,
        std::collections::BTreeSet::from([
            "ambiguous",
            "failed",
            "last_failed_at",
            "last_started_at",
            "last_succeeded_at",
            "oldest_uncertain_claimed_at",
            "pending",
            "sending",
            "stale_sending",
            "suppressed",
            "uncertain",
        ]),
    );
    Ok(())
}

#[laravel::test]
async fn dispatch_heartbeat_is_recorded_even_when_no_mail_is_pending(_app: Application) -> laravel::Result<()> {
    app::newsletters::infrastructure::dispatch_monitored().await?;
    let health = PostgresOperations
        .delivery_health(laravel::now().timestamp().as_second())
        .await?;
    assert!(health.last_started_at.is_some());
    assert!(health.last_succeeded_at.is_some());
    assert_eq!(health.last_failed_at, None);
    Ok(())
}

#[laravel::test]
async fn platform_dashboard_remains_available_when_delivery_health_fails(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    db::transaction(async move |tx| {
        tx.query("INSERT INTO platform_administrators(user_id) VALUES($1)")
            .bind(admin.id)
            .statement()
            .await?;
        tx.query("DROP TABLE newsletter_dispatch_monitor").statement().await?;
        Ok(())
    })
    .await?;

    app.get(urls::platform()?)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("PlatformAdmin")
        .has("waitlist")
        .has("accounts")
        .has("audit")
        .equals("deliveryHealth", json!(null));
    Ok(())
}
