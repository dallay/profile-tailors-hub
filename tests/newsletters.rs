use app::{
    models::User,
    newsletters::ports::{DeliveryMode, MailError, MailReceipt, Mailer, OutboundMessage},
};
use laravel::{
    db::{self, col},
    testing::prelude::*,
};

#[laravel::test]
async fn subscribers_and_drafts_are_private_and_suppressions_persist(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Newsletter test"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Newsletter test"))
        .value::<u64>("id")
        .await?
        .unwrap();
    let root = format!("/w/{workspace}/newsletters");
    app.get(&root).await.assert_redirect();
    app.get(&root).acting_as(&other).await.assert_not_found();
    app.get(format!("/w/{workspace}/feedback"))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.get(format!("/w/{workspace}/feedback"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Feedback");
    let subscriber = format!("{root}/subscribers");
    let valid = json!({"email":" Person@Example.test ","consent_source":"Web form 2026-12-01","confirmed":true});
    app.post(&subscriber)
        .acting_as(&other)
        .json(valid.clone())
        .await
        .assert_not_found();
    app.post(&subscriber)
        .acting_as(&owner)
        .json(json!({"email":"person@example.test","consent_source":"form","confirmed":false}))
        .await
        .assert_status(422);
    app.post(&subscriber)
        .acting_as(&owner)
        .json(valid.clone())
        .await
        .assert_ok();
    let id = db::table("newsletter_subscribers")
        .filter(col("workspace_id").eq(workspace))
        .value::<u64>("id")
        .await?
        .unwrap();
    let unsubscribe = format!("{subscriber}/{id}/unsubscribe");
    app.post(&unsubscribe)
        .acting_as(&other)
        .json(json!({}))
        .await
        .assert_not_found();
    app.post(&unsubscribe)
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(&subscriber)
        .acting_as(&owner)
        .json(valid)
        .await
        .assert_status(409);
    app.assert_database_has(
        "newsletter_subscribers",
        json!({"id":id,"email":"person@example.test","status":"unsubscribed"}),
    )
    .await;
    let drafts = format!("{root}/campaigns");
    app.post(&drafts)
        .acting_as(&owner)
        .json(json!({"subject":"Hello","body":"First draft"}))
        .await
        .assert_ok();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<u64>("id")
        .await?
        .unwrap();
    app.post(format!("{drafts}/{campaign}"))
        .acting_as(&other)
        .json(json!({"subject":"Wrong","body":"No","revision":1}))
        .await
        .assert_not_found();
    app.post(format!("{drafts}/{campaign}"))
        .acting_as(&owner)
        .json(json!({"subject":"Updated","body":"Next draft","revision":1}))
        .await
        .assert_ok();
    app.post(format!("{drafts}/{campaign}"))
        .acting_as(&owner)
        .json(json!({"subject":"Stale","body":"No","revision":1}))
        .await
        .assert_status(409);
    app.assert_database_has("newsletter_campaigns", json!({"id":campaign,"subject":"Updated"}))
        .await;
    let payloads = db::table("outbox_events")
        .filter(col("kind").eq("newsletters.changed.v1"))
        .count()
        .await?;
    assert_eq!(payloads, 4);
    Ok(())
}

#[laravel::test]
async fn public_confirmation_and_unsubscribe_are_explicit_and_scoped(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Public list"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Public list"))
        .value::<u64>("id")
        .await?
        .unwrap();
    let mail = laravel::mail::fake();
    let signup = format!("/newsletters/subscribe/{workspace}");
    app.post(&signup)
        .json(json!({"email":"visitor@example.test","consent":false}))
        .await
        .assert_status(422);
    app.post(&signup)
        .json(json!({"email":"visitor@example.test","consent":true}))
        .await
        .assert_ok();
    mail.assert_queued_to::<laravel::mail::Message>("visitor@example.test");
    let subscriber = db::table("newsletter_subscribers").filter(col("workspace_id").eq(workspace));
    let id = subscriber.clone().value::<u64>("id").await?.unwrap();
    app.assert_database_has("newsletter_subscribers", json!({"id":id,"status":"pending"}))
        .await;
    let captured = std::sync::Mutex::new(String::new());
    mail.assert_queued_where::<laravel::mail::Message>(|queued| {
        let token = queued
            .text()
            .and_then(|text| text.split("/newsletters/confirm/").nth(1))
            .and_then(|part| part.split_whitespace().next());
        if let Some(token) = token {
            *captured.lock().unwrap() = token.to_owned();
            true
        } else {
            false
        }
    });
    let token = captured.into_inner().unwrap();
    let confirm = format!("/newsletters/confirm/{token}");
    app.get(&confirm).await.assert_ok();
    app.assert_database_has("newsletter_subscribers", json!({"id":id,"status":"pending"}))
        .await;
    app.post(&confirm).await.assert_ok();
    app.post(&confirm).await.assert_not_found();
    let token = app::newsletters::unsubscribe::link_token(workspace, id)?;
    let path = format!("/newsletters/unsubscribe/{token}");
    app.get(&path).await.assert_ok();
    app.post(&path).await.assert_ok();
    app.assert_database_has("newsletter_subscribers", json!({"id":id,"status":"unsubscribed"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn global_provider_suppression_rejects_an_existing_confirmation_token(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Suppressed confirmation"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Suppressed confirmation"))
        .value::<u64>("id")
        .await?
        .unwrap();
    let mail = laravel::mail::fake();
    app.post(format!("/newsletters/subscribe/{workspace}"))
        .json(json!({"email":"visitor@example.test","consent":true}))
        .await
        .assert_ok();
    let subscriber = db::table("newsletter_subscribers")
        .filter(col("workspace_id").eq(workspace))
        .value::<u64>("id")
        .await?
        .unwrap();
    let captured = std::sync::Mutex::new(String::new());
    mail.assert_queued_where::<laravel::mail::Message>(|queued| {
        let token = queued
            .text()
            .and_then(|text| text.split("/newsletters/confirm/").nth(1))
            .and_then(|part| part.split_whitespace().next());
        if let Some(token) = token {
            *captured.lock().unwrap() = token.to_owned();
            true
        } else {
            false
        }
    });
    let token = captured.into_inner().unwrap();
    db::transaction(async move |tx| {
        tx.query("INSERT INTO newsletter_global_suppressions(email,reason,created_at) VALUES($1,'bounced',$2)")
            .bind("visitor@example.test")
            .bind(laravel::now().timestamp().as_second())
            .statement()
            .await?;
        Ok(())
    })
    .await?;

    app.post(format!("/newsletters/confirm/{token}"))
        .await
        .assert_not_found();
    app.assert_database_has("newsletter_subscribers", json!({"id":subscriber,"status":"pending"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn campaigns_send_once_and_skip_unsubscribed_recipients(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Campaign"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Campaign"))
        .value::<u64>("id")
        .await?
        .unwrap();
    let root = format!("/w/{workspace}/newsletters");
    for email in ["first@example.test", "second@example.test"] {
        app.post(format!("{root}/subscribers"))
            .acting_as(&owner)
            .json(json!({"email":email,"consent_source":"confirmed signup","confirmed":true}))
            .await
            .assert_ok();
    }
    let second = db::table("newsletter_subscribers")
        .filter(col("email").eq("second@example.test"))
        .value::<u64>("id")
        .await?
        .unwrap();
    app.post(format!("{root}/campaigns"))
        .acting_as(&owner)
        .json(json!({"subject":"Hello","body":"Body"}))
        .await
        .assert_ok();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<u64>("id")
        .await?
        .unwrap();
    let send = format!("{root}/campaigns/{campaign}/send");
    app.post(&send)
        .acting_as(&owner)
        .json(json!({"revision":1}))
        .await
        .assert_ok();
    app.post(&send)
        .acting_as(&owner)
        .json(json!({"revision":1}))
        .await
        .assert_status(409);
    app.post(format!("{root}/subscribers/{second}/unsubscribe"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    let mail = laravel::mail::fake();
    app::newsletters::infrastructure::dispatch().await?;
    app::newsletters::infrastructure::dispatch().await?;
    mail.assert_sent_to::<laravel::mail::Message>("first@example.test");
    mail.assert_sent_times::<laravel::mail::Message>(1);
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"subscriber_id":second,"state":"suppressed"}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn interrupted_deliveries_are_not_resent(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Recovery"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Recovery"))
        .value::<u64>("id")
        .await?
        .unwrap();
    let root = format!("/w/{workspace}/newsletters");
    app.post(format!("{root}/subscribers"))
        .acting_as(&owner)
        .json(json!({"email":"recovery@example.test","consent_source":"form","confirmed":true}))
        .await
        .assert_ok();
    app.post(format!("{root}/campaigns"))
        .acting_as(&owner)
        .json(json!({"subject":"Hello","body":"Body"}))
        .await
        .assert_ok();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<u64>("id")
        .await?
        .unwrap();
    app.post(format!("{root}/campaigns/{campaign}/send"))
        .acting_as(&owner)
        .json(json!({"revision":1}))
        .await
        .assert_ok();
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_deliveries SET state='sending',claimed_at=$1 WHERE campaign_id=$2")
            .bind(laravel::now().timestamp().as_second() - 301)
            .bind(campaign)
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    let mail = laravel::mail::fake();
    app::newsletters::infrastructure::dispatch().await?;
    mail.assert_nothing_sent();
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"uncertain"}),
    )
    .await;
    Ok(())
}

#[derive(Default)]
struct RecordingMailer {
    messages: std::sync::Mutex<Vec<(OutboundMessage, DeliveryMode)>>,
}

impl Mailer for RecordingMailer {
    async fn deliver(&self, message: OutboundMessage, mode: DeliveryMode) -> Result<MailReceipt, MailError> {
        self.messages.lock().unwrap().push((message, mode));
        Ok(MailReceipt {
            provider_message_id: Some("normalized-provider-id".to_owned()),
        })
    }
}

async fn queue_test_campaign(app: &Application) -> laravel::Result<u64> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Injected mailer"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Injected mailer"))
        .value::<u64>("id")
        .await?
        .unwrap();
    let root = format!("/w/{workspace}/newsletters");
    app.post(format!("{root}/subscribers"))
        .acting_as(&owner)
        .json(json!({"email":"injected@example.test","consent_source":"form","confirmed":true}))
        .await
        .assert_ok();
    app.post(format!("{root}/campaigns"))
        .acting_as(&owner)
        .json(json!({"subject":"Port test","body":"Message body"}))
        .await
        .assert_ok();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<u64>("id")
        .await?
        .unwrap();
    app.post(format!("{root}/campaigns/{campaign}/send"))
        .acting_as(&owner)
        .json(json!({"revision":1}))
        .await
        .assert_ok();

    Ok(campaign)
}

#[laravel::test]
async fn campaign_delivery_uses_an_injected_mailer_and_persists_its_normalized_result(
    app: Application,
) -> laravel::Result<()> {
    let campaign = queue_test_campaign(&app).await?;
    let mailer = RecordingMailer::default();
    assert!(app::newsletters::delivery::deliver_one_with(&mailer).await?);
    let (message, mode) = mailer.messages.into_inner().unwrap().remove(0);

    assert_eq!(mode, DeliveryMode::Immediate);
    assert_eq!(message.recipient, "injected@example.test");
    assert_eq!(message.subject, "Port test");
    assert!(message.text.contains("Message body"));
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"sent","provider_message_id":"normalized-provider-id"}),
    )
    .await;
    Ok(())
}

struct SlowMailer;

impl Mailer for SlowMailer {
    async fn deliver(&self, message: OutboundMessage, _: DeliveryMode) -> Result<MailReceipt, MailError> {
        let reference = message.tags[0].1.clone();
        db::transaction(async move |tx| {
            tx.query("UPDATE newsletter_deliveries SET state='uncertain' WHERE provider_ref=$1 AND state='sending' RETURNING campaign_id")
                .bind(reference).select_one().await?.unwrap();
            Ok(())
        }).await.unwrap();
        Ok(MailReceipt {
            provider_message_id: Some("late-receipt".to_owned()),
        })
    }
}

#[laravel::test]
async fn late_success_reconciles_the_expired_claim(app: Application) -> laravel::Result<()> {
    let campaign = queue_test_campaign(&app).await?;
    assert!(app::newsletters::delivery::deliver_one_with(&SlowMailer).await?);
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"sent","provider_message_id":"late-receipt"}),
    )
    .await;
    Ok(())
}
