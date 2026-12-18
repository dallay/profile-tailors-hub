use app::models::User;
use base64::{Engine, engine::general_purpose::STANDARD};
use hmac::{Hmac, KeyInit, Mac};
use laravel::{
    db::{self, col},
    testing::prelude::*,
};
use sha2::Sha256;

fn test_app() -> Application {
    app::testing::configure()
        .with_envs([(
            "RESEND_WEBHOOK_SECRET",
            "whsec_MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY=",
        )])
        .create()
}
fn signature(id: &str, timestamp: &str, body: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(b"0123456789abcdef0123456789abcdef").unwrap();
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
fn bounce_event(reference: &str, email: &str, bounce_type: &str) -> String {
    json!({
        "type":"email.bounced",
        "data":{"email_id":"provider-message-1","to":[email],"tags":{"newsletter_delivery":reference},"bounce":{"type":bounce_type}}
    })
    .to_string()
}
fn confirmation_bounce_event(email: &str) -> String {
    json!({
        "type":"email.bounced",
        "data":{"email_id":"confirmation-provider-message","to":[email],"tags":{"newsletter_confirmation":"public_signup"},"bounce":{"type":"Permanent"}}
    })
    .to_string()
}
async fn send(app: &Application, id: &str, body: &str, sig: &str, timestamp: &str) -> laravel::testing::TestResponse {
    app.post(app::routes::api::urls::resend_webhook().unwrap())
        .header("content-type", "application/json")
        .header("svix-id", id)
        .header("svix-timestamp", timestamp)
        .header("svix-signature", sig)
        .body(body.to_owned())
        .await
}

async fn create_workspace(app: &Application, owner: &User, name: &str) -> laravel::Result<u64> {
    app.post(app::routes::web::urls::create_workspace()?)
        .acting_as(owner)
        .json(json!({"name":name}))
        .await
        .assert_ok();
    Ok(db::table("workspaces")
        .filter(col("name").eq(name))
        .value::<u64>("id")
        .await?
        .unwrap())
}

#[laravel::test(app = test_app)]
async fn signed_events_reconcile_and_persist_suppression(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Webhooks").await?;
    app.post(app::routes::web::urls::newsletter_subscribers(workspace)?)
        .acting_as(&owner)
        .form([
            ("email", "person@example.test"),
            ("consent_source", "form"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    app.post(app::routes::web::urls::newsletter_campaigns(workspace)?)
        .acting_as(&owner)
        .form([("subject", "Hello"), ("body", "Body")])
        .await
        .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<u64>("id")
        .await?
        .unwrap();
    let subscriber = db::table("newsletter_subscribers")
        .filter(col("workspace_id").eq(workspace))
        .value::<u64>("id")
        .await?
        .unwrap();
    app.post(app::routes::web::urls::newsletter_campaign_send(workspace, campaign)?)
        .acting_as(&owner)
        .form([("revision", "1")])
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
        app.post(app::routes::web::urls::newsletter_subscribers(workspace)?)
            .acting_as(&owner)
            .form([
                ("email", email),
                ("consent_source", "confirmed signup"),
                ("confirmed", "true"),
            ])
            .await
            .assert_redirect();
        app.post(app::routes::web::urls::newsletter_campaigns(workspace)?)
            .acting_as(&owner)
            .form([("subject", "Hello"), ("body", "Body")])
            .await
            .assert_redirect();
        let campaign = db::table("newsletter_campaigns")
            .filter(col("workspace_id").eq(workspace))
            .value::<u64>("id")
            .await?
            .unwrap();
        app.post(app::routes::web::urls::newsletter_campaign_send(workspace, campaign)?)
            .acting_as(&owner)
            .form([("revision", "1")])
            .await
            .assert_redirect();
    }

    let origin_campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(origin))
        .value::<u64>("id")
        .await?
        .unwrap();
    let second_campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(second))
        .value::<u64>("id")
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
        .value::<u64>("id")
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
    app.post(app::routes::web::urls::newsletter_subscribers(future)?)
        .acting_as(&owner)
        .form([
            ("email", email),
            ("consent_source", "confirmed signup"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    let future_subscriber = db::table("newsletter_subscribers")
        .filter(col("workspace_id").eq(future))
        .value::<u64>("id")
        .await?
        .unwrap();
    app.assert_database_has(
        "newsletter_subscribers",
        json!({"id":future_subscriber,"email":email,"status":"subscribed"}),
    )
    .await;
    app.post(app::routes::web::urls::newsletter_campaigns(future)?)
        .acting_as(&owner)
        .form([("subject", "Future campaign"), ("body", "Body")])
        .await
        .assert_redirect();
    let future_campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(future))
        .value::<u64>("id")
        .await?
        .unwrap();
    app.post(app::routes::web::urls::newsletter_campaign_send(
        future,
        future_campaign,
    )?)
    .acting_as(&owner)
    .form([("revision", "1")])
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

    app.post(app::routes::web::urls::newsletter_subscribe(future)?)
        .form([("email", email), ("consent", "true")])
        .await
        .assert_redirect();
    mail.assert_queued_times::<laravel::mail::Message>(0);
    app.assert_database_count("newsletter_subscribers", 3).await;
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
    app.post(app::routes::web::urls::newsletter_subscribe(workspace)?)
        .form([("email", email), ("consent", "true")])
        .await
        .assert_redirect();
    mail.assert_queued_times::<laravel::mail::Message>(1);

    let body = confirmation_bounce_event(email);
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
    app.post(app::routes::web::urls::newsletter_subscribe(workspace)?)
        .form([("email", email), ("consent", "true")])
        .await
        .assert_redirect();
    mail.assert_queued_times::<laravel::mail::Message>(1);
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
    app.post(app::routes::web::urls::newsletter_subscribers(source)?)
        .acting_as(&owner)
        .form([
            ("email", email),
            ("consent_source", "confirmed signup"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    app.post(app::routes::web::urls::newsletter_campaigns(source)?)
        .acting_as(&owner)
        .form([("subject", "Hello"), ("body", "Body")])
        .await
        .assert_redirect();
    app.post(app::routes::web::urls::newsletter_subscribers(target)?)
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
        .value::<u64>("id")
        .await?
        .unwrap();
    app.post(app::routes::web::urls::newsletter_campaign_send(source, campaign)?)
        .acting_as(&owner)
        .form([("revision", "1")])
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
    app.post(app::routes::web::urls::newsletter_subscribers(workspace)?)
        .acting_as(&owner)
        .form([
            ("email", email),
            ("consent_source", "confirmed signup"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    app.post(app::routes::web::urls::newsletter_campaigns(workspace)?)
        .acting_as(&owner)
        .form([("subject", "Hello"), ("body", "Body")])
        .await
        .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<u64>("id")
        .await?
        .unwrap();
    app.post(app::routes::web::urls::newsletter_campaign_send(workspace, campaign)?)
        .acting_as(&owner)
        .form([("revision", "1")])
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
async fn temporary_bounce_fails_delivery_without_global_suppression(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Temporary bounce").await?;
    app.post(app::routes::web::urls::newsletter_subscribers(workspace)?)
        .acting_as(&owner)
        .form([
            ("email", "temporary@example.test"),
            ("consent_source", "confirmed signup"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    app.post(app::routes::web::urls::newsletter_campaigns(workspace)?)
        .acting_as(&owner)
        .form([("subject", "Hello"), ("body", "Body")])
        .await
        .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<u64>("id")
        .await?
        .unwrap();
    app.post(app::routes::web::urls::newsletter_campaign_send(workspace, campaign)?)
        .acting_as(&owner)
        .form([("revision", "1")])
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
    let timestamp = laravel::now().timestamp().as_second().to_string();
    let bounced = bounce_event(&reference, "temporary@example.test", "Temporary");
    let signature = signature("msg_temporary_bounce", &timestamp, &bounced);
    send(&app, "msg_temporary_bounce", &bounced, &signature, &timestamp)
        .await
        .assert_ok();

    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"failed","provider_outcome":"bounced_temporary"}),
    )
    .await;
    app.get(app::routes::web::urls::newsletter_index(workspace)?)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Newsletters")
        .equals("campaigns.data.0.failed", 1);
    app.assert_database_count("newsletter_global_suppressions", 0).await;
    app.assert_database_has(
        "newsletter_subscribers",
        json!({"email":"temporary@example.test","status":"subscribed"}),
    )
    .await;
    app::newsletters::infrastructure::dispatch().await?;
    mail.assert_sent_times::<laravel::mail::Message>(1);
    Ok(())
}

#[laravel::test(app = test_app)]
async fn rejects_tampered_and_stale_signed_requests(app: Application) -> laravel::Result<()> {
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
