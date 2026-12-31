use app::http::handlers::{newsletters, workspaces};
use app::models::User;
use app::newsletters::infrastructure::resend_webhook;
use base64::{Engine, engine::general_purpose::STANDARD};
use hmac::{Hmac, KeyInit, Mac};
use laravel::prelude::route;
use laravel::{
    db::{self, col},
    testing::prelude::*,
};
use sha2::Sha256;

mod newsletter_support;

// Test-only key; production webhook credentials remain random.
const TEST_WEBHOOK_KEY: [u8; 32] = [0x42; 32];

fn test_app() -> Application {
    let secret = format!("whsec_{}", STANDARD.encode(TEST_WEBHOOK_KEY));
    app::testing::configure()
        .with_envs([("RESEND_WEBHOOK_SECRET", secret.as_str())])
        .create()
}
fn signature(id: &str, timestamp: &str, body: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(TEST_WEBHOOK_KEY.as_slice()).unwrap();
    mac.update(format!("{id}.{timestamp}.{body}").as_bytes());
    format!("v1,{}", STANDARD.encode(mac.finalize().into_bytes()))
}
fn event(kind: &str, reference: &str, email: &str) -> String {
    let mut event = json!({"type":kind,"data":{"email_id":"provider-message-1","to":[email],"tags":{"newsletter_delivery":reference}}});
    if kind == "email.bounced" {
        event["data"]["bounce"] = json!({"type":"Permanent"});
    }
    event.to_string()
}
fn bounce_event(reference: &str, email: &str, bounce_type: &str, message_id: &str) -> String {
    json!({
        "type":"email.bounced",
        "data":{"email_id":message_id,"to":[email],"tags":{"newsletter_delivery":reference},"bounce":{"type":bounce_type}}
    })
    .to_string()
}
fn confirmation_event(kind: &str, reference: &str, email: &str) -> String {
    let mut event = json!({
        "type":kind,
        "data":{"email_id":"confirmation-provider-message","to":[email],"tags":{"newsletter_delivery":reference,"newsletter_confirmation":"public_signup"}}
    });
    if kind == "email.bounced" {
        event["data"]["bounce"] = json!({"type":"Permanent"});
    }
    event.to_string()
}
fn confirmation_bounce_event(reference: &str, email: &str) -> String {
    confirmation_event("email.bounced", reference, email)
}
async fn send(app: &Application, id: &str, body: &str, sig: &str, timestamp: &str) -> laravel::testing::TestResponse {
    app.post(route!(resend_webhook::receive).unwrap())
        .header("content-type", "application/json")
        .header("svix-id", id)
        .header("svix-timestamp", timestamp)
        .header("svix-signature", sig)
        .body(body.to_owned())
        .await
}

async fn create_workspace(app: &Application, owner: &User, name: &str) -> laravel::Result<uuid::Uuid> {
    app.post(route!(workspaces::create)?)
        .acting_as(owner)
        .json(json!({"name":name}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq(name))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    app.get(format!("/w/{workspace}/newsletters"))
        .acting_as(owner)
        .await
        .assert_inertia()
        .component("Newsletters");
    Ok(workspace)
}

#[laravel::test(app = test_app)]
async fn signed_events_reconcile_and_persist_suppression(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Webhooks").await?;
    app.post(route!(newsletters::subscribe, workspace)?)
        .acting_as(&owner)
        .form([
            ("email", "person@example.test"),
            ("consent_source", "form"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    app.post(route!(newsletters::create, workspace)?)
        .acting_as(&owner)
        .form([("subject", "Hello"), ("body", "Body")])
        .await
        .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let subscriber = db::table("newsletter_subscribers")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let review = newsletter_support::review_token(&app, &owner, workspace, campaign)
        .await
        .expect("an owner gets a review token");
    app.post(route!(newsletters::send, workspace, campaign)?)
        .acting_as(&owner)
        .form([("revision", "1"), ("review", review.as_str()), ("acknowledged", "true")])
        .await
        .assert_redirect();
    let mail = laravel::mail::fake();
    app::newsletters::infrastructure::dispatch().await?;
    mail.assert_sent_times::<laravel::mail::Message>(1);
    let reference = db::table("newsletter_deliveries")
        .filter(col("campaign_id").eq(campaign))
        .value::<String>("provider_ref")
        .await?
        .unwrap();
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_deliveries SET state='uncertain' WHERE campaign_id=$1")
            .bind(campaign)
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    let ts = laravel::now().timestamp().as_second().to_string();
    let delivered = event("email.delivered", &reference, "person@example.test");
    send(&app, "msg_bad", &delivered, "v1,YmFk", &ts)
        .await
        .assert_status(401);
    let sig = signature("msg_delivered", &ts, &delivered);
    send(&app, "msg_delivered", &delivered, &sig, &ts).await.assert_ok();
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"sent","provider_outcome":"delivered"}),
    )
    .await;
    let bounced = event("email.bounced", &reference, "person@example.test");
    let sig = signature("msg_bounced", &ts, &bounced);
    send(&app, "msg_bounced", &bounced, &sig, &ts).await.assert_ok();
    send(&app, "msg_bounced", &bounced, &sig, &ts).await.assert_ok();
    app.assert_database_has(
        "newsletter_subscribers",
        json!({"id":subscriber,"status":"unsubscribed"}),
    )
    .await;
    app.assert_database_has(
        "newsletter_provider_suppressions",
        json!({"subscriber_id":subscriber,"reason":"bounced"}),
    )
    .await;
    app.assert_database_count("newsletter_provider_suppressions", 1).await;
    let suppression_activities: i64 = db::transaction(async |tx| {
        tx.query("SELECT COUNT(*) AS count FROM outbox_events WHERE kind=$1 AND payload->>'action'=$2")
            .bind("workspaces.changed.v1")
            .bind("newsletter_provider_suppression")
            .select_one()
            .await?
            .unwrap()
            .try_get("count")
    })
    .await?;
    assert_eq!(suppression_activities, 1);
    let sent = event("email.sent", &reference, "person@example.test");
    send(&app, "msg_late", &sent, &signature("msg_late", &ts, &sent), &ts)
        .await
        .assert_ok();
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"suppressed","provider_outcome":"bounced"}),
    )
    .await;
    Ok(())
}

#[laravel::test(app = test_app)]
async fn permanent_bounce_suppresses_address_across_workspaces(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let origin = create_workspace(&app, &owner, "Bounce origin").await?;
    let second = create_workspace(&app, &owner, "Bounce second").await?;
    let future = create_workspace(&app, &owner, "Bounce future").await?;
    let email = "shared@example.test";

    for workspace in [origin, second] {
        app.post(route!(newsletters::subscribe, workspace)?)
            .acting_as(&owner)
            .form([
                ("email", email),
                ("consent_source", "confirmed signup"),
                ("confirmed", "true"),
            ])
            .await
            .assert_redirect();
        app.post(route!(newsletters::create, workspace)?)
            .acting_as(&owner)
            .form([("subject", "Hello"), ("body", "Body")])
            .await
            .assert_redirect();
        let campaign = db::table("newsletter_campaigns")
            .filter(col("workspace_id").eq(workspace))
            .value::<uuid::Uuid>("id")
            .await?
            .unwrap();
        let review = newsletter_support::review_token(&app, &owner, workspace, campaign)
            .await
            .expect("an owner gets a review token");
        app.post(route!(newsletters::send, workspace, campaign)?)
            .acting_as(&owner)
            .form([("revision", "1"), ("review", review.as_str()), ("acknowledged", "true")])
            .await
            .assert_redirect();
    }

    let origin_campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(origin))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let second_campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(second))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let mail = laravel::mail::fake();
    app::newsletters::infrastructure::deliver_one().await?;
    mail.assert_sent_times::<laravel::mail::Message>(1);

    let reference = db::table("newsletter_deliveries")
        .filter(col("campaign_id").eq(origin_campaign))
        .value::<String>("provider_ref")
        .await?
        .unwrap();
    let timestamp = laravel::now().timestamp().as_second().to_string();
    let bounced = event("email.bounced", &reference, email);
    let bounce_signature = signature("msg_global_bounce", &timestamp, &bounced);
    send(&app, "msg_global_bounce", &bounced, &bounce_signature, &timestamp)
        .await
        .assert_ok();
    let complained = event("email.complained", &reference, email);
    let complaint_signature = signature("msg_global_complaint", &timestamp, &complained);
    send(
        &app,
        "msg_global_complaint",
        &complained,
        &complaint_signature,
        &timestamp,
    )
    .await
    .assert_ok();
    let late_bounce = event("email.bounced", &reference, email);
    let late_bounce_signature = signature("msg_global_late_bounce", &timestamp, &late_bounce);
    send(
        &app,
        "msg_global_late_bounce",
        &late_bounce,
        &late_bounce_signature,
        &timestamp,
    )
    .await
    .assert_ok();

    let second_subscriber = db::table("newsletter_subscribers")
        .filter(col("workspace_id").eq(second))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    app.assert_database_has(
        "newsletter_subscribers",
        json!({"id":second_subscriber,"status":"unsubscribed"}),
    )
    .await;
    app.assert_database_has(
        "newsletter_provider_suppressions",
        json!({"subscriber_id":second_subscriber,"reason":"complained"}),
    )
    .await;
    app.assert_database_has(
        "newsletter_global_suppressions",
        json!({"email":email,"reason":"complained"}),
    )
    .await;
    app.post(route!(newsletters::subscribe, future)?)
        .acting_as(&owner)
        .form([
            ("email", email),
            ("consent_source", "confirmed signup"),
            ("confirmed", "true"),
        ])
        .await
        .assert_status(409);
    app.assert_database_count("newsletter_subscribers", 2).await;
    app.post(route!(newsletters::create, future)?)
        .acting_as(&owner)
        .form([("subject", "Future campaign"), ("body", "Body")])
        .await
        .assert_redirect();
    let future_campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(future))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let review = newsletter_support::review_token(&app, &owner, future, future_campaign)
        .await
        .expect("an owner gets a review token");
    app.post(route!(newsletters::send, future, future_campaign)?)
        .acting_as(&owner)
        .form([("revision", "1"), ("review", review.as_str()), ("acknowledged", "true")])
        .await
        .assert_redirect();
    app.assert_database_count("newsletter_deliveries", 2).await;
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":second_campaign,"state":"suppressed"}),
    )
    .await;

    app::newsletters::infrastructure::dispatch().await?;
    mail.assert_sent_times::<laravel::mail::Message>(1);

    app.post(route!(newsletters::public_subscribe, future)?)
        .json(json!({"email":email,"consent":true}))
        .await
        .assert_redirect();
    mail.assert_sent_times::<laravel::mail::Message>(1);
    app.assert_database_count("newsletter_subscribers", 2).await;
    db::transaction(async move |tx| {
        tx.query("DELETE FROM workspaces WHERE id=$1")
            .bind(origin)
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    app.assert_database_has(
        "newsletter_global_suppressions",
        json!({"email":email,"reason":"complained"}),
    )
    .await;
    Ok(())
}

#[laravel::test(app = test_app)]
async fn permanent_bounce_of_confirmation_email_suppresses_future_signups(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Confirmation bounce").await?;
    let email = "confirmation-bounce@example.test";
    let mail = laravel::mail::fake();
    app.post(route!(newsletters::public_subscribe, workspace)?)
        .json(json!({"email":email,"consent":true}))
        .await
        .assert_redirect();
    let messages = mail.sent::<laravel::mail::Message>();
    assert_eq!(messages.len(), 1);
    let reference = messages[0]
        .tags()
        .iter()
        .find(|(name, _)| name == "newsletter_delivery")
        .unwrap()
        .1
        .clone();

    let body = confirmation_bounce_event(&reference, email);
    let timestamp = laravel::now().timestamp().as_second().to_string();
    let signature = signature("msg_confirmation_bounce", &timestamp, &body);
    send(&app, "msg_confirmation_bounce", &body, &signature, &timestamp)
        .await
        .assert_ok();

    app.assert_database_has(
        "newsletter_global_suppressions",
        json!({"email":email,"reason":"bounced"}),
    )
    .await;
    app.assert_database_has("newsletter_subscribers", json!({"email":email,"status":"unsubscribed"}))
        .await;
    app.post(route!(newsletters::public_subscribe, workspace)?)
        .json(json!({"email":email,"consent":true}))
        .await
        .assert_redirect();
    mail.assert_sent_times::<laravel::mail::Message>(1);
    app.assert_database_count("newsletter_subscribers", 1).await;

    Ok(())
}

#[laravel::test(app = test_app)]
async fn permanent_bounce_after_source_workspace_deletion_still_suppresses_other_workspaces(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let source = create_workspace(&app, &owner, "Purged delivery").await?;
    let target = create_workspace(&app, &owner, "Retained subscriber").await?;
    let email = "purged-delivery@example.test";
    app.post(route!(newsletters::subscribe, source)?)
        .acting_as(&owner)
        .form([
            ("email", email),
            ("consent_source", "confirmed signup"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    app.post(route!(newsletters::create, source)?)
        .acting_as(&owner)
        .form([("subject", "Hello"), ("body", "Body")])
        .await
        .assert_redirect();
    app.post(route!(newsletters::subscribe, target)?)
        .acting_as(&owner)
        .form([
            ("email", email),
            ("consent_source", "confirmed signup"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(source))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let review = newsletter_support::review_token(&app, &owner, source, campaign)
        .await
        .expect("an owner gets a review token");
    app.post(route!(newsletters::send, source, campaign)?)
        .acting_as(&owner)
        .form([("revision", "1"), ("review", review.as_str()), ("acknowledged", "true")])
        .await
        .assert_redirect();
    let mail = laravel::mail::fake();
    app::newsletters::infrastructure::deliver_one().await?;
    mail.assert_sent_times::<laravel::mail::Message>(1);
    let reference = db::table("newsletter_deliveries")
        .filter(col("campaign_id").eq(campaign))
        .value::<String>("provider_ref")
        .await?
        .unwrap();
    db::transaction(async move |tx| {
        tx.query("DELETE FROM workspaces WHERE id=$1")
            .bind(source)
            .statement()
            .await?;
        Ok(())
    })
    .await?;

    let timestamp = laravel::now().timestamp().as_second().to_string();
    let bounced = event("email.bounced", &reference, email);
    let signature = signature("msg_after_purge", &timestamp, &bounced);
    send(&app, "msg_after_purge", &bounced, &signature, &timestamp)
        .await
        .assert_ok();

    app.assert_database_has(
        "newsletter_global_suppressions",
        json!({"email":email,"reason":"bounced"}),
    )
    .await;
    app.assert_database_has(
        "newsletter_subscribers",
        json!({"workspace_id":target,"email":email,"status":"unsubscribed"}),
    )
    .await;
    Ok(())
}

#[laravel::test(app = test_app)]
async fn provider_message_id_alone_reconciles_an_uncertain_delivery(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "ID-only reconciliation").await?;
    let email = "reconcile@example.test";
    app.post(route!(newsletters::subscribe, workspace)?)
        .acting_as(&owner)
        .form([
            ("email", email),
            ("consent_source", "confirmed signup"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    app.post(route!(newsletters::create, workspace)?)
        .acting_as(&owner)
        .form([("subject", "Hello"), ("body", "Body")])
        .await
        .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let review = newsletter_support::review_token(&app, &owner, workspace, campaign)
        .await
        .expect("an owner gets a review token");
    app.post(route!(newsletters::send, workspace, campaign)?)
        .acting_as(&owner)
        .form([("revision", "1"), ("review", review.as_str()), ("acknowledged", "true")])
        .await
        .assert_redirect();
    let mail = laravel::mail::fake();
    app::newsletters::infrastructure::dispatch().await?;
    mail.assert_sent_times::<laravel::mail::Message>(1);

    let provider_id = "resend-known-id";
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_deliveries SET state='uncertain',provider_message_id=$1 WHERE campaign_id=$2")
            .bind(provider_id)
            .bind(campaign)
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    let timestamp = laravel::now().timestamp().as_second().to_string();
    let delivered = json!({
        "type":"email.delivered",
        "data":{"email_id":provider_id,"to":[email],"tags":{}}
    })
    .to_string();
    let signature = signature("msg_id_only_delivery", &timestamp, &delivered);
    send(&app, "msg_id_only_delivery", &delivered, &signature, &timestamp)
        .await
        .assert_ok();

    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"sent","provider_outcome":"delivered"}),
    )
    .await;
    app::newsletters::infrastructure::dispatch().await?;
    mail.assert_sent_times::<laravel::mail::Message>(1);
    Ok(())
}

#[laravel::test(app = test_app)]
async fn oversized_webhook_bodies_are_rejected(app: Application) -> laravel::Result<()> {
    let body = json!({
        "type":"email.sent",
        "data":{"email_id":"provider-message-large","to":["large@example.test"],"tags":{}},
        "padding":"x".repeat(64 * 1024 + 1),
    })
    .to_string();
    let timestamp = laravel::now().timestamp().as_second().to_string();
    let signature = signature("msg_oversized", &timestamp, &body);

    send(&app, "msg_oversized", &body, &signature, &timestamp)
        .await
        .assert_status(413);
    app.assert_database_count("newsletter_provider_events", 0).await;
    Ok(())
}

#[laravel::test(app = test_app)]
async fn signed_unsupported_webhook_does_not_require_email_fields(app: Application) -> laravel::Result<()> {
    let body = json!({"type":"contact.updated","data":{"id":"contact-1"}}).to_string();
    let timestamp = laravel::now().timestamp().as_second().to_string();
    let signature = signature("msg_unsupported", &timestamp, &body);

    send(&app, "msg_unsupported", &body, &signature, &timestamp)
        .await
        .assert_ok();
    app.assert_database_count("newsletter_provider_events", 0).await;

    Ok(())
}

#[laravel::test(app = test_app)]
async fn nonpermanent_bounces_fail_deliveries_without_global_suppression(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Nonpermanent bounces").await?;
    let bounce_types = [
        (
            "temporary@example.test",
            "Temporary",
            "bounced_temporary",
            "msg_temporary_bounce",
        ),
        (
            "transient@example.test",
            "Transient",
            "bounced_temporary",
            "msg_transient_bounce",
        ),
        (
            "undetermined@example.test",
            "Undetermined",
            "bounced_undetermined",
            "msg_undetermined_bounce",
        ),
    ];
    for (email, _, _, _) in bounce_types {
        app.post(route!(newsletters::subscribe, workspace)?)
            .acting_as(&owner)
            .form([
                ("email", email),
                ("consent_source", "confirmed signup"),
                ("confirmed", "true"),
            ])
            .await
            .assert_redirect();
    }
    app.post(route!(newsletters::create, workspace)?)
        .acting_as(&owner)
        .form([("subject", "Hello"), ("body", "Body")])
        .await
        .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let review = newsletter_support::review_token(&app, &owner, workspace, campaign)
        .await
        .expect("an owner gets a review token");
    app.post(route!(newsletters::send, workspace, campaign)?)
        .acting_as(&owner)
        .form([("revision", "1"), ("review", review.as_str()), ("acknowledged", "true")])
        .await
        .assert_redirect();
    let mail = laravel::mail::fake();
    app::newsletters::infrastructure::dispatch().await?;
    mail.assert_sent_times::<laravel::mail::Message>(3);
    for (email, bounce_type, outcome, event_id) in bounce_types {
        let subscriber = db::table("newsletter_subscribers")
            .filter(col("email").eq(email))
            .value::<uuid::Uuid>("id")
            .await?
            .unwrap();
        let reference = db::table("newsletter_deliveries")
            .filter(col("campaign_id").eq(campaign))
            .filter(col("subscriber_id").eq(subscriber))
            .value::<String>("provider_ref")
            .await?
            .unwrap();
        let timestamp = laravel::now().timestamp().as_second().to_string();
        let bounced = bounce_event(&reference, email, bounce_type, event_id);
        let signature = signature(event_id, &timestamp, &bounced);
        send(&app, event_id, &bounced, &signature, &timestamp).await.assert_ok();
        app.assert_database_has(
            "newsletter_deliveries",
            json!({"campaign_id":campaign,"subscriber_id":subscriber,"state":"failed","provider_outcome":outcome}),
        )
        .await;
        app.assert_database_has("newsletter_subscribers", json!({"id":subscriber,"status":"subscribed"}))
            .await;
    }
    app.get(format!("{}?tab=issues", route!(newsletters::index, workspace)?))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Newsletters")
        .equals("campaigns.data.0.failed", 3);
    app.assert_database_count("newsletter_global_suppressions", 0).await;
    app::newsletters::infrastructure::dispatch().await?;
    mail.assert_sent_times::<laravel::mail::Message>(3);
    Ok(())
}

#[laravel::test(app = test_app)]
async fn rejects_tampered_and_stale_signed_requests(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let body = event(
        "email.delivered",
        "0123456789abcdef0123456789abcdef",
        "person@example.test",
    );
    let current = laravel::now().timestamp().as_second();
    let now = current.to_string();
    let altered = event(
        "email.bounced",
        "0123456789abcdef0123456789abcdef",
        "person@example.test",
    );
    let tampered_signature = signature("msg_tampered", &now, &body);
    send(&app, "msg_tampered", &altered, &tampered_signature, &now)
        .await
        .assert_status(401);
    for (id, offset) in [("msg_old", -301), ("msg_future", 301)] {
        let timestamp = (current + offset).to_string();
        let signature = signature(id, &timestamp, &body);
        send(&app, id, &body, &signature, &timestamp).await.assert_status(401);
    }
    app.assert_database_count("newsletter_provider_events", 0).await;
    Ok(())
}

#[laravel::test(app = test_app)]
async fn confirmation_bounces_and_complaints_block_future_signups(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Confirmations").await?;
    let future = create_workspace(&app, &owner, "Future").await?;
    for reason in ["bounced", "complained"] {
        let mail = laravel::mail::fake();
        let email = format!("{reason}@example.test");
        let input = json!({"email":email,"consent":true});
        app.post(route!(newsletters::public_subscribe, workspace)?)
            .header("x-inertia", "true")
            .json(input.clone())
            .await
            .assert_redirect();
        let messages = mail.sent::<laravel::mail::Message>();
        let (_, reference) = messages[0]
            .tags()
            .iter()
            .find(|(key, _)| key == "newsletter_delivery")
            .unwrap();
        let body = confirmation_event(&format!("email.{reason}"), reference, &email);
        let ts = laravel::now().timestamp().as_second().to_string();
        send(&app, reason, &body, &signature(reason, &ts, &body), &ts)
            .await
            .assert_ok();
        app.assert_database_has("newsletter_global_suppressions", json!({"email":email,"reason":reason}))
            .await;
        app.assert_database_has("newsletter_subscribers", json!({"email":email,"status":"unsubscribed"}))
            .await;
        app.post(route!(newsletters::public_subscribe, future)?)
            .json(input)
            .await
            .assert_redirect();
        mail.assert_sent_times::<laravel::mail::Message>(1);
    }
    app.assert_database_count("newsletter_subscribers", 2).await;
    Ok(())
}

#[laravel::test(app = test_app)]
async fn confirmation_event_with_mismatched_recipient_does_not_suppress_address(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Confirmation correlation").await?;
    let mail = laravel::mail::fake();
    app.post(route!(newsletters::public_subscribe, workspace)?)
        .header("x-inertia", "true")
        .json(json!({"email":"intended@example.test","consent":true}))
        .await
        .assert_redirect();
    let queued = mail.sent::<laravel::mail::Message>();
    let reference = queued[0]
        .tags()
        .iter()
        .find(|(name, _)| name == "newsletter_delivery")
        .unwrap()
        .1
        .clone();
    let body = json!({
        "type":"email.bounced",
        "data":{
            "email_id":"confirmation-provider-message",
            "to":["victim@example.test"],
            "tags":{"newsletter_delivery":reference,"newsletter_confirmation":"public_signup"},
            "bounce":{"type":"Permanent"}
        }
    })
    .to_string();
    let timestamp = laravel::now().timestamp().as_second().to_string();
    let signature = signature("msg_mismatched_confirmation", &timestamp, &body);

    send(&app, "msg_mismatched_confirmation", &body, &signature, &timestamp)
        .await
        .assert_ok();

    app.assert_database_count("newsletter_global_suppressions", 0).await;
    app.assert_database_has(
        "newsletter_subscribers",
        json!({"email":"intended@example.test","status":"pending"}),
    )
    .await;
    Ok(())
}

#[laravel::test(app = test_app)]
async fn confirmation_bounce_after_workspace_deletion_still_suppresses_address(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let origin = create_workspace(&app, &owner, "Deleted confirmation origin").await?;
    let second = create_workspace(&app, &owner, "Surviving confirmation subscriber").await?;
    let email = "shared-confirmation@example.test";
    let mail = laravel::mail::fake();
    app.post(route!(newsletters::public_subscribe, origin)?)
        .header("x-inertia", "true")
        .json(json!({"email":email,"consent":true}))
        .await
        .assert_redirect();
    app.post(route!(newsletters::subscribe, second)?)
        .acting_as(&owner)
        .form([
            ("email", email),
            ("consent_source", "confirmed signup"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    let subscriber = db::table("newsletter_subscribers")
        .filter(col("workspace_id").eq(second))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let queued = mail.sent::<laravel::mail::Message>();
    let reference = queued[0]
        .tags()
        .iter()
        .find(|(name, _)| name == "newsletter_delivery")
        .unwrap()
        .1
        .clone();
    db::transaction(async move |tx| {
        tx.query("DELETE FROM workspaces WHERE id=$1")
            .bind(origin)
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    let body = json!({
        "type":"email.bounced",
        "data":{
            "email_id":"confirmation-provider-message",
            "to":[email],
            "tags":{"newsletter_delivery":reference,"newsletter_confirmation":"public_signup"},
            "bounce":{"type":"Permanent"}
        }
    })
    .to_string();
    let timestamp = laravel::now().timestamp().as_second().to_string();
    let signature = signature("msg_confirmation_after_purge", &timestamp, &body);

    send(&app, "msg_confirmation_after_purge", &body, &signature, &timestamp)
        .await
        .assert_ok();

    app.assert_database_has("newsletter_global_suppressions", json!({"email":email}))
        .await;
    app.assert_database_has(
        "newsletter_subscribers",
        json!({"id":subscriber,"status":"unsubscribed"}),
    )
    .await;
    Ok(())
}

#[laravel::test(app = test_app)]
async fn unissued_delivery_reference_cannot_suppress_address(app: Application) -> laravel::Result<()> {
    let email = "unrelated@example.test";
    let reference = "0123456789abcdef0123456789abcdef";
    let body = event("email.bounced", reference, email);
    let timestamp = laravel::now().timestamp().as_second().to_string();
    let signature = signature("msg_unissued_reference", &timestamp, &body);

    send(&app, "msg_unissued_reference", &body, &signature, &timestamp)
        .await
        .assert_ok();

    app.assert_database_count("newsletter_global_suppressions", 0).await;
    Ok(())
}

#[laravel::test(app = test_app)]
async fn mismatched_reference_and_message_id_do_not_reconcile_delivery(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let first_workspace = create_workspace(&app, &owner, "First correlation target").await?;
    let second_workspace = create_workspace(&app, &owner, "Second correlation target").await?;
    let email = "shared-target@example.test";
    let mut deliveries = Vec::new();
    for (workspace, name) in [(first_workspace, "First"), (second_workspace, "Second")] {
        app.post(route!(newsletters::subscribe, workspace)?)
            .acting_as(&owner)
            .form([
                ("email", email),
                ("consent_source", "confirmed signup"),
                ("confirmed", "true"),
            ])
            .await
            .assert_redirect();
        app.post(route!(newsletters::create, workspace)?)
            .acting_as(&owner)
            .form([("subject", name), ("body", "Body")])
            .await
            .assert_redirect();
        let campaign = db::table("newsletter_campaigns")
            .filter(col("workspace_id").eq(workspace))
            .value::<uuid::Uuid>("id")
            .await?
            .unwrap();
        let review = newsletter_support::review_token(&app, &owner, workspace, campaign)
            .await
            .expect("an owner gets a review token");
        app.post(route!(newsletters::send, workspace, campaign)?)
            .acting_as(&owner)
            .form([("revision", "1"), ("review", review.as_str()), ("acknowledged", "true")])
            .await
            .assert_redirect();
        let subscriber = db::table("newsletter_subscribers")
            .filter(col("workspace_id").eq(workspace))
            .value::<uuid::Uuid>("id")
            .await?
            .unwrap();
        deliveries.push((campaign, subscriber));
    }
    let mail = laravel::mail::fake();
    app::newsletters::infrastructure::dispatch().await?;
    mail.assert_sent_times::<laravel::mail::Message>(2);
    let first_reference = db::table("newsletter_deliveries")
        .filter(col("campaign_id").eq(deliveries[0].0))
        .value::<String>("provider_ref")
        .await?
        .unwrap();
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_deliveries SET provider_message_id='provider-message-b' WHERE campaign_id=$1 AND subscriber_id=$2")
            .bind(deliveries[1].0)
            .bind(deliveries[1].1)
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    let body = json!({
        "type":"email.bounced",
        "data":{
            "email_id":"provider-message-b",
            "to":[email],
            "tags":{"newsletter_delivery":first_reference},
            "bounce":{"type":"Permanent"}
        }
    })
    .to_string();
    let timestamp = laravel::now().timestamp().as_second().to_string();
    let signature = signature("msg_conflicting_identifiers", &timestamp, &body);

    send(&app, "msg_conflicting_identifiers", &body, &signature, &timestamp)
        .await
        .assert_ok();

    app.assert_database_count("newsletter_global_suppressions", 0).await;
    let outcomes: i64 = db::transaction(async |tx| {
        let row = tx
            .query("SELECT COUNT(*) AS count FROM newsletter_deliveries WHERE provider_outcome IS NOT NULL")
            .select_one()
            .await?
            .unwrap();
        row.try_get("count")
    })
    .await?;
    assert_eq!(outcomes, 0);
    Ok(())
}

#[laravel::test(app = test_app)]
async fn members_can_page_beyond_two_hundred_records(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "History").await?;
    let publication = db::table("newsletter_publications")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("main publication");
    db::transaction(async move |tx| {
        tx.query(
            "INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at)
         SELECT $1,$2,i || '@example.test','form',1 FROM generate_series(1,201) i",
        )
        .bind(workspace)
        .bind(publication)
        .statement()
        .await?;
        tx.query(
            "INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,created_at,updated_at)
         SELECT $1,$2,'Draft ' || i,'Body',1,1 FROM generate_series(1,201) i",
        )
        .bind(workspace)
        .bind(publication)
        .statement()
        .await?;
        Ok(())
    })
    .await?;
    let drafts_url = format!(
        "{}?publicationId={publication}&tab=drafts",
        route!(newsletters::index, workspace)?
    );
    let subscribers_url = format!(
        "{}?publicationId={publication}&tab=subscribers",
        route!(newsletters::index, workspace)?
    );
    app.get(&drafts_url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("accountName", &owner.name)
        .equals("campaigns.data.49.subject", "Draft 152");
    app.get(&subscribers_url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("subscribers.data.49.email", "152@example.test");
    app.get(format!("{drafts_url}&subscribers_page=5&campaigns_page=5"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("campaigns.current_page", 5)
        .equals("campaigns.data.0.subject", "Draft 1");
    app.get(format!("{subscribers_url}&subscribers_page=5&campaigns_page=5"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("subscribers.current_page", 5)
        .equals("subscribers.data.0.email", "1@example.test");
    Ok(())
}
