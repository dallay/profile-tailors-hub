//! Slice P0-4 (`docs/architecture/newsletter-send-confirmation.md`): the server reviews a draft
//! before it is sent, and sending reruns those checks and records what was confirmed.

use app::newsletters::ports::{DeliveryMode, MailError, MailReceipt, Mailer, OutboundMessage};
use laravel::{
    db::{self, col, values},
    testing::prelude::*,
    time::ToSpan,
};

mod newsletter_support;
use newsletter_support::{Fixture, confirmation, fixture, refused_rollback, review_token};

#[path = "../database/migrations/2026_12_27_000000_newsletter_send_confirmation.rs"]
mod send_confirmation_migration;

const ROLLBACK: &str = include_str!("../database/rollbacks/newsletter_send_confirmation.sql");
const MIGRATION: &str = "2026_12_27_000000_newsletter_send_confirmation";
/// The rollback is for this migration only; inside the abandoned transaction, forget later ones.
const FORGET_LATER: &str = "DELETE FROM migrations WHERE migration > '2026_12_27_000000_newsletter_send_confirmation'";

async fn draft(app: &Application, f: &Fixture, publication: uuid::Uuid, subject: &str, body: &str) -> uuid::Uuid {
    app.post(format!(
        "/w/{}/newsletters/campaigns?publicationId={publication}",
        f.workspace
    ))
    .acting_as(&f.member)
    .json(json!({ "subject": subject, "body": body }))
    .await
    .assert_redirect();
    db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(f.workspace))
        .filter(col("subject").eq(subject))
        .value::<uuid::Uuid>("id")
        .await
        .expect("query")
        .expect("draft")
}

async fn subscribe(app: &Application, f: &Fixture, publication: uuid::Uuid, email: &str) {
    newsletter_support::subscribe(app, &f.owner, f.workspace, publication, email).await;
}

/// Reviews the draft as the owner and returns the review token the page would post.
async fn token(app: &Application, f: &Fixture, id: uuid::Uuid) -> String {
    review_token(app, &f.owner, f.workspace, id)
        .await
        .expect("an owner gets a review token")
}

/// A sending domain and the publication's sender, written directly: no provider is called.
async fn sender(
    workspace: uuid::Uuid,
    publication: uuid::Uuid,
    domain: &'static str,
    status: &'static str,
) -> laravel::Result<uuid::Uuid> {
    db::transaction(async move |tx| {
        let id = tx
            .query("INSERT INTO newsletter_domains(workspace_id,provider,provider_domain_id,domain_name,region,status,created_at,updated_at) VALUES($1,'resend',$2,$2,'us-east-1',$3,1,1) RETURNING id")
            .bind(workspace)
            .bind(domain)
            .bind(status)
            .scalar::<uuid::Uuid>()
            .await?
            .expect("domain id");
        tx.query("INSERT INTO newsletter_publication_senders(publication_id,workspace_id,from_name,from_email,domain_id,updated_at) VALUES($1,$2,$3,$4,$5,1)
                  ON CONFLICT(publication_id) DO UPDATE SET from_name=excluded.from_name,from_email=excluded.from_email,domain_id=excluded.domain_id")
            .bind(publication)
            .bind(workspace)
            .bind(format!("Letters from {domain}"))
            .bind(format!("hello@{domain}"))
            .bind(id)
            .statement()
            .await?;
        Ok::<_, laravel::Error>(id)
    })
    .await
}

fn review_url(f: &Fixture, id: uuid::Uuid) -> String {
    format!("/w/{}/newsletters/campaigns/{id}/review", f.workspace)
}

fn send_url(f: &Fixture, id: uuid::Uuid, publication: uuid::Uuid) -> String {
    format!(
        "/w/{}/newsletters/campaigns/{id}/send?publicationId={publication}",
        f.workspace
    )
}

fn codes(page: &laravel::inertia::AssertablePage, list: &str) -> Vec<String> {
    page.prop(&format!("review.{list}"))
        .and_then(serde_json::Value::as_array)
        .expect("check list")
        .iter()
        .map(|check| check["code"].as_str().expect("code").to_owned())
        .collect()
}

#[derive(Debug, PartialEq)]
struct Confirmation {
    state: String,
    revision: i64,
    confirmed_by: Option<uuid::Uuid>,
    confirmed_revision: Option<i64>,
    audience_rule: Option<String>,
    recipient_count: Option<i32>,
    sender_from_email: Option<String>,
    sender_domain_id: Option<uuid::Uuid>,
    confirmed: bool,
}

async fn recorded(id: uuid::Uuid) -> laravel::Result<Confirmation> {
    let row = db::transaction(async move |tx| {
        tx.query("SELECT state,revision,confirmed_by,confirmed_revision,audience_rule,recipient_count,sender_from_email,sender_domain_id,confirmed_at IS NOT NULL AS confirmed FROM newsletter_campaigns WHERE id=$1")
            .bind(id)
            .select_one()
            .await
    })
    .await?
    .expect("campaign row");
    Ok(Confirmation {
        state: row.try_get("state")?,
        revision: row.try_get("revision")?,
        confirmed_by: row.try_get("confirmed_by")?,
        confirmed_revision: row.try_get("confirmed_revision")?,
        audience_rule: row.try_get("audience_rule")?,
        recipient_count: row.try_get("recipient_count")?,
        sender_from_email: row.try_get("sender_from_email")?,
        sender_domain_id: row.try_get("sender_domain_id")?,
        confirmed: row.try_get("confirmed")?,
    })
}

async fn deliveries(id: uuid::Uuid) -> laravel::Result<i64> {
    Ok(db::table("newsletter_deliveries")
        .filter(col("campaign_id").eq(id))
        .count()
        .await? as i64)
}

#[laravel::test]
async fn the_review_lists_the_servers_blockers_and_recommendations(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Review checks").await?;
    let id = draft(&app, &f, f.main, "Reviewed issue", "Hello readers").await;

    // No subscriber yet and no publication sender: one blocker and one recommendation.
    for user in [&f.owner, &f.member] {
        let response = app.get(review_url(&f, id)).acting_as(user).await;
        response.assert_ok();
        let page = response.assert_inertia();
        let page = page
            .component("NewsletterCampaignReview")
            .equals("campaign.id", id)
            .equals("campaign.subject", "Reviewed issue")
            .equals("activePublication.id", f.main)
            .equals("review.revision", 1)
            .equals("review.recipients", 0)
            .equals("review.sender", serde_json::Value::Null);
        assert_eq!(codes(page, "blockers"), ["no_recipients"]);
        assert_eq!(codes(page, "recommendations"), ["platform_sender"]);
        assert_eq!(page.prop("review.blockers.0.step"), Some(&json!("audience")));
    }

    // Two readers, one of them globally suppressed: the count matches who would be sent to.
    subscribe(&app, &f, f.main, "reader@example.test").await;
    subscribe(&app, &f, f.main, "bounced@example.test").await;
    subscribe(&app, &f, f.second, "elsewhere@example.test").await;
    db::table("newsletter_global_suppressions")
        .insert(values! { email: "bounced@example.test", reason: "complained", created_at: 1_i64 })
        .await?;
    let response = app.get(review_url(&f, id)).acting_as(&f.owner).await;
    let page = response.assert_inertia();
    let page = page.equals("review.recipients", 1);
    assert!(codes(page, "blockers").is_empty());

    // A publication sender on an unverified domain would fail every delivery.
    sender(f.workspace, f.main, "pending.example.test", "pending").await?;
    let response = app.get(review_url(&f, id)).acting_as(&f.owner).await;
    let page = response.assert_inertia();
    let page = page
        .equals("review.sender.fromEmail", "hello@pending.example.test")
        .equals("review.sender.domainStatus", "pending");
    assert_eq!(codes(page, "blockers"), ["sender_unverified"]);
    assert_eq!(page.prop("review.blockers.0.step"), Some(&json!("sender")));
    assert!(codes(page, "recommendations").is_empty());

    // A verified sender clears it; a message close to the size limit is pointed out.
    sender(f.workspace, f.main, "news.example.test", "verified").await?;
    let large = draft(&app, &f, f.main, "Large issue", &"y".repeat(95_000)).await;
    let response = app.get(review_url(&f, large)).acting_as(&f.owner).await;
    let page = response.assert_inertia();
    assert!(codes(&page, "blockers").is_empty());
    assert_eq!(codes(&page, "recommendations"), ["large_email"]);
    assert_eq!(page.prop("review.recommendations.0.step"), Some(&json!("content")));
    Ok(())
}

#[laravel::test]
async fn the_review_stays_inside_its_workspace_and_publication(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Review scope").await?;
    let other = fixture(&app, "Review elsewhere").await?;
    let id = draft(&app, &f, f.main, "Scoped issue", "Hello").await;

    app.get(format!("{}?publicationId={}", review_url(&f, id), f.second))
        .acting_as(&f.owner)
        .await
        .assert_not_found();
    app.get(format!("/w/{}/newsletters/campaigns/{id}/review", other.workspace))
        .acting_as(&other.owner)
        .await
        .assert_not_found();
    app.get(review_url(&f, id))
        .acting_as(&other.owner)
        .await
        .assert_not_found();
    app.get(review_url(&f, uuid::Uuid::from_u128(0)))
        .acting_as(&f.owner)
        .await
        .assert_not_found();

    // Only a draft is reviewed; a queued issue has nothing left to confirm.
    subscribe(&app, &f, f.main, "reader@example.test").await;
    let reviewed = token(&app, &f, id).await;
    app.post(send_url(&f, id, f.main))
        .acting_as(&f.owner)
        .json(confirmation(1, &reviewed))
        .await
        .assert_redirect();
    app.get(review_url(&f, id)).acting_as(&f.owner).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn sending_reruns_the_blockers_and_changes_nothing_when_refused(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Send refusals").await?;
    let id = draft(&app, &f, f.main, "Refused issue", "Hello").await;
    let untouched = Confirmation {
        state: "draft".to_owned(),
        revision: 1,
        confirmed_by: None,
        confirmed_revision: None,
        audience_rule: None,
        recipient_count: None,
        sender_from_email: None,
        sender_domain_id: None,
        confirmed: false,
    };

    // Zero recipients is a blocker, rechecked when the owner confirms.
    let empty = token(&app, &f, id).await;
    app.post(send_url(&f, id, f.main))
        .acting_as(&f.owner)
        .json(confirmation(1, &empty))
        .await
        .assert_invalid(&["review"]);
    assert_eq!(recorded(id).await?, untouched);
    assert_eq!(deliveries(id).await?, 0);

    // An unverified publication sender is a blocker too.
    subscribe(&app, &f, f.main, "reader@example.test").await;
    sender(f.workspace, f.main, "pending.example.test", "pending").await?;
    let unverified = token(&app, &f, id).await;
    app.post(send_url(&f, id, f.main))
        .acting_as(&f.owner)
        .json(confirmation(1, &unverified))
        .await
        .assert_invalid(&["review"]);
    assert_eq!(recorded(id).await?, untouched);

    // Members prepare drafts but never send (D3), and get no review token to send with.
    sender(f.workspace, f.main, "news.example.test", "verified").await?;
    let reviewed = token(&app, &f, id).await;
    assert_eq!(review_token(&app, &f.member, f.workspace, id).await, None);
    app.post(send_url(&f, id, f.main))
        .acting_as(&f.member)
        .json(confirmation(1, &reviewed))
        .await
        .assert_forbidden();
    // A stale revision, or the wrong publication, is a conflict.
    app.post(send_url(&f, id, f.main))
        .acting_as(&f.owner)
        .json(confirmation(7, &reviewed))
        .await
        .assert_status(409);
    app.post(send_url(&f, id, f.second))
        .acting_as(&f.owner)
        .json(confirmation(1, &reviewed))
        .await
        .assert_status(409);
    assert_eq!(recorded(id).await?, untouched);
    assert_eq!(deliveries(id).await?, 0);

    // The Inertia form the review page posts queues it.
    let response = app
        .post(send_url(&f, id, f.main))
        .acting_as(&f.owner)
        .header("X-Inertia", "true")
        .form([
            ("revision", "1"),
            ("review", reviewed.as_str()),
            ("acknowledged", "true"),
        ])
        .await;
    response.assert_redirect();
    assert_eq!(recorded(id).await?.state, "queued");
    Ok(())
}

#[laravel::test]
async fn a_send_without_a_genuine_acknowledged_review_is_refused(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Send evidence").await?;
    let other = fixture(&app, "Send evidence elsewhere").await?;
    let id = draft(&app, &f, f.main, "Evidence issue", "Hello").await;
    let elsewhere = draft(&app, &f, f.main, "Other issue", "Hello").await;
    subscribe(&app, &f, f.main, "reader@example.test").await;
    let second_owner = app::models::User::factory().create().await?;
    db::table("workspace_memberships")
        .insert(values! { workspace_id: f.workspace, user_id: second_owner.id, role: "owner" })
        .await?;
    let reviewed = token(&app, &f, id).await;
    let refused = async |user: &app::models::User, body: serde_json::Value| {
        app.post(send_url(&f, id, f.main))
            .acting_as(user)
            .json(body)
            .await
            .assert_invalid(&["review"]);
    };

    // No review at all, a forged one, or one for another issue or workspace.
    refused(&f.owner, json!({ "revision": 1, "acknowledged": true })).await;
    refused(&f.owner, confirmation(1, "not-a-review")).await;
    refused(&f.owner, confirmation(1, &token(&app, &f, elsewhere).await)).await;
    let foreign_draft = draft(&app, &other, other.main, "Foreign issue", "Hello").await;
    let foreign = review_token(&app, &other.owner, other.workspace, foreign_draft)
        .await
        .expect("token");
    refused(&f.owner, confirmation(1, &foreign)).await;
    // A review shown to one owner doesn't let another owner confirm it.
    refused(&second_owner, confirmation(1, &reviewed)).await;
    // The owner must acknowledge what the review showed.
    refused(&f.owner, json!({ "revision": 1, "review": reviewed })).await;
    refused(
        &f.owner,
        json!({ "revision": 1, "review": reviewed, "acknowledged": false }),
    )
    .await;
    assert!(!recorded(id).await?.confirmed);
    assert_eq!(deliveries(id).await?, 0);

    // A review expires; an hour later it must be opened again.
    app.freeze_time();
    let expiring = token(&app, &f, id).await;
    app.travel(61.minutes());
    app.post(send_url(&f, id, f.main))
        .acting_as(&f.owner)
        .json(confirmation(1, &expiring))
        .await
        .assert_status(409);
    assert!(!recorded(id).await?.confirmed);

    // The genuine review works once; replaying it is a conflict and sends nothing more.
    let fresh = token(&app, &f, id).await;
    app.post(send_url(&f, id, f.main))
        .acting_as(&f.owner)
        .json(confirmation(1, &fresh))
        .await
        .assert_redirect();
    app.post(send_url(&f, id, f.main))
        .acting_as(&f.owner)
        .json(confirmation(1, &fresh))
        .await
        .assert_status(409);
    assert_eq!(deliveries(id).await?, 1);
    Ok(())
}

#[laravel::test]
async fn a_review_goes_stale_when_the_sender_changes_after_it(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Stale sender").await?;
    subscribe(&app, &f, f.main, "reader@example.test").await;
    let second_owner = app::models::User::factory().create().await?;
    db::table("workspace_memberships")
        .insert(values! { workspace_id: f.workspace, user_id: second_owner.id, role: "owner" })
        .await?;

    // Platform sender reviewed, then another owner sets a verified custom sender: the draft's
    // revision doesn't move, but the old review no longer describes the send.
    let id = draft(&app, &f, f.main, "Platform to custom", "Hello").await;
    let reviewed = token(&app, &f, id).await;
    let custom = sender(f.workspace, f.main, "custom.example.test", "verified").await?;
    app.post(send_url(&f, id, f.main))
        .acting_as(&f.owner)
        .json(confirmation(1, &reviewed))
        .await
        .assert_status(409);
    assert!(!recorded(id).await?.confirmed);
    assert_eq!(deliveries(id).await?, 0);
    // A fresh review shows the new sender and confirming it records that sender.
    let fresh = token(&app, &f, id).await;
    app.post(send_url(&f, id, f.main))
        .acting_as(&f.owner)
        .json(confirmation(1, &fresh))
        .await
        .assert_redirect();
    assert_eq!(recorded(id).await?.sender_domain_id, Some(custom));

    // Custom sender A reviewed, then switched to verified custom sender B.
    let id = draft(&app, &f, f.main, "Custom to custom", "Hello").await;
    let reviewed = token(&app, &f, id).await;
    sender(f.workspace, f.main, "other.example.test", "verified").await?;
    app.post(send_url(&f, id, f.main))
        .acting_as(&f.owner)
        .json(confirmation(1, &reviewed))
        .await
        .assert_status(409);
    assert!(!recorded(id).await?.confirmed);

    // Custom sender reviewed, then the publication goes back to the platform sender.
    let id = draft(&app, &f, f.main, "Custom to platform", "Hello").await;
    let reviewed = token(&app, &f, id).await;
    app.post(format!(
        "/w/{}/newsletters/publications/{}/sender?publicationId={}",
        f.workspace, f.main, f.main
    ))
    .acting_as(&second_owner)
    .header("X-Inertia", "true")
    .form([("use_global", "true")])
    .await
    .assert_redirect();
    app.post(send_url(&f, id, f.main))
        .acting_as(&f.owner)
        .json(confirmation(1, &reviewed))
        .await
        .assert_status(409);
    assert!(!recorded(id).await?.confirmed);
    assert_eq!(deliveries(id).await?, 0);
    Ok(())
}

#[laravel::test]
async fn a_review_goes_stale_when_the_audience_grows_but_not_when_it_shrinks(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Stale audience").await?;
    subscribe(&app, &f, f.main, "one@example.test").await;
    subscribe(&app, &f, f.main, "two@example.test").await;

    // Someone subscribes after the review: the owner never saw that count, so nothing queues.
    let id = draft(&app, &f, f.main, "Grown audience", "Hello").await;
    let reviewed = token(&app, &f, id).await;
    subscribe(&app, &f, f.main, "three@example.test").await;
    app.post(send_url(&f, id, f.main))
        .acting_as(&f.owner)
        .json(confirmation(1, &reviewed))
        .await
        .assert_status(409);
    assert!(!recorded(id).await?.confirmed);
    assert_eq!(deliveries(id).await?, 0);

    // Someone unsubscribes after the review: fewer people than reviewed is safe, and the
    // record says how many were actually queued.
    let reviewed = token(&app, &f, id).await;
    let leaving = db::table("newsletter_subscribers")
        .filter(col("email").eq("one@example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("subscriber");
    app.post(format!(
        "/w/{}/newsletters/subscribers/{leaving}/unsubscribe?publicationId={}",
        f.workspace, f.main
    ))
    .acting_as(&f.owner)
    .header("X-Inertia", "true")
    .form([("confirm", "true")])
    .await
    .assert_redirect();
    app.post(send_url(&f, id, f.main))
        .acting_as(&f.owner)
        .json(confirmation(1, &reviewed))
        .await
        .assert_redirect();
    assert_eq!(recorded(id).await?.recipient_count, Some(2));
    assert_eq!(deliveries(id).await?, 2);
    Ok(())
}

#[derive(Default)]
struct RecordingMailer {
    senders: std::sync::Mutex<Vec<Option<String>>>,
}

impl Mailer for RecordingMailer {
    async fn deliver(&self, message: OutboundMessage, _mode: DeliveryMode) -> Result<MailReceipt, MailError> {
        self.senders.lock().unwrap().push(message.from_email);
        Ok(MailReceipt {
            provider_message_id: None,
        })
    }
}

#[laravel::test]
async fn confirming_records_the_snapshot_and_delivery_sends_from_it(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Send snapshot").await?;
    let workspace = f.workspace;
    let id = draft(&app, &f, f.main, "Snapshot issue", "Hello readers").await;
    for email in ["one@example.test", "two@example.test", "three@example.test"] {
        subscribe(&app, &f, f.main, email).await;
    }
    let domain = sender(workspace, f.main, "news.example.test", "verified").await?;

    let reviewed = token(&app, &f, id).await;
    app.post(send_url(&f, id, f.main))
        .acting_as(&f.owner)
        .json(confirmation(1, &reviewed))
        .await
        .assert_redirect();
    assert_eq!(
        recorded(id).await?,
        Confirmation {
            state: "queued".to_owned(),
            revision: 2,
            confirmed_by: Some(f.owner.id),
            confirmed_revision: Some(1),
            audience_rule: Some("publication_subscribed_not_suppressed".to_owned()),
            recipient_count: Some(3),
            sender_from_email: Some("hello@news.example.test".to_owned()),
            sender_domain_id: Some(domain),
            confirmed: true,
        }
    );
    assert_eq!(deliveries(id).await?, 3);

    // The detail page shows what was confirmed.
    app.get(format!("/w/{workspace}/newsletters/campaigns/{id}"))
        .acting_as(&f.member)
        .await
        .assert_inertia()
        .equals("campaign.confirmation.recipients", 3)
        .equals("campaign.confirmation.revision", 1)
        .equals("campaign.confirmation.senderEmail", "hello@news.example.test");

    // Changing the publication sender mid-delivery doesn't change who the issue is from.
    let mailer = RecordingMailer::default();
    assert!(app::newsletters::delivery::deliver_one_with(&mailer).await?);
    sender(workspace, f.main, "other.example.test", "verified").await?;
    assert!(app::newsletters::delivery::deliver_one_with(&mailer).await?);
    assert_eq!(
        *mailer.senders.lock().unwrap(),
        [
            Some("hello@news.example.test".to_owned()),
            Some("hello@news.example.test".to_owned())
        ]
    );

    // The recorded domain must still be verified when the email goes out.
    db::table("newsletter_domains")
        .filter(col("id").eq(domain))
        .update(values! { status: "pending" })
        .await?;
    assert!(app::newsletters::delivery::deliver_one_with(&mailer).await?);
    assert_eq!(
        mailer.senders.lock().unwrap().len(),
        2,
        "nothing sent from an unverified domain"
    );
    app.assert_database_has("newsletter_deliveries", json!({ "campaign_id": id, "state": "failed" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn the_platform_sender_and_unconfirmed_issues_keep_todays_behavior(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Send legacy").await?;
    let workspace = f.workspace;
    let main = f.main;
    subscribe(&app, &f, main, "reader@example.test").await;

    // With no publication sender the platform sender is recorded as such: no sender fields.
    let id = draft(&app, &f, main, "Platform issue", "Hello").await;
    let reviewed = token(&app, &f, id).await;
    app.post(send_url(&f, id, main))
        .acting_as(&f.owner)
        .json(confirmation(1, &reviewed))
        .await
        .assert_redirect();
    let platform = recorded(id).await?;
    assert!(platform.confirmed);
    assert_eq!((platform.sender_from_email, platform.sender_domain_id), (None, None));
    let mailer = RecordingMailer::default();
    assert!(app::newsletters::delivery::deliver_one_with(&mailer).await?);

    // An issue queued the way the code before this change queues it still reads the live sender.
    sender(workspace, main, "live.example.test", "verified").await?;
    let legacy = db::transaction(async move |tx| {
        let id = tx
            .query("INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,revision,state,created_at,updated_at) VALUES($1,$2,'Legacy','Body',2,'queued',1,1) RETURNING id")
            .bind(workspace)
            .bind(main)
            .scalar::<uuid::Uuid>()
            .await?
            .expect("legacy id");
        tx.query("INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,publication_id) SELECT $1,id,publication_id FROM newsletter_subscribers WHERE publication_id=$2")
            .bind(id)
            .bind(main)
            .statement()
            .await?;
        Ok::<_, laravel::Error>(id)
    })
    .await?;
    assert!(!recorded(legacy).await?.confirmed);
    assert!(app::newsletters::delivery::deliver_one_with(&mailer).await?);
    assert_eq!(
        *mailer.senders.lock().unwrap(),
        [None, Some("hello@live.example.test".to_owned())]
    );
    Ok(())
}

async fn refused(prepare: &'static str) -> String {
    refused_rollback(FORGET_LATER, ROLLBACK, prepare).await
}

#[laravel::test]
async fn the_rollback_drops_the_columns_while_nothing_is_confirmed_and_reapplies(
    app: Application,
) -> laravel::Result<()> {
    let f = fixture(&app, "Rollback empty").await?;
    let id = draft(&app, &f, f.main, "Unsent", "Hello").await;
    let outcome = db::transaction(async move |tx| {
        tx.query(FORGET_LATER).statement().await?;
        tx.query(ROLLBACK).statement().await?;
        let columns = tx
            .query("SELECT count(*) FROM information_schema.columns WHERE table_name='newsletter_campaigns' AND column_name IN ('confirmed_at','recipient_count','sender_from_email')")
            .scalar::<i64>()
            .await?;
        assert_eq!(columns, Some(0), "columns dropped");
        let recorded = tx
            .query("SELECT count(*) FROM migrations WHERE migration=$1")
            .bind(MIGRATION)
            .scalar::<i64>()
            .await?;
        assert_eq!(recorded, Some(0), "so the next deploy applies it again");
        let body = tx
            .query("SELECT body FROM newsletter_campaigns WHERE id=$1")
            .bind(id)
            .scalar::<String>()
            .await?;
        assert_eq!(body.as_deref(), Some("Hello"), "the draft is untouched");

        send_confirmation_migration::migrate(tx).await?;
        let confirmed = tx
            .query("SELECT confirmed_at IS NULL FROM newsletter_campaigns WHERE id=$1")
            .bind(id)
            .scalar::<bool>()
            .await?;
        assert_eq!(confirmed, Some(true), "reapplied, and the draft is still unconfirmed");
        Err::<(), _>(laravel::Error::msg("abandon the rollback"))
    })
    .await;
    let error = outcome.expect_err("abandoned").to_string();
    assert!(error.contains("abandon the rollback"), "{error}");
    assert!(!recorded(id).await?.confirmed);
    Ok(())
}

#[laravel::test]
async fn the_rollback_refuses_once_an_issue_is_confirmed(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Rollback confirmed").await?;
    let id = draft(&app, &f, f.main, "Sent", "Hello").await;
    subscribe(&app, &f, f.main, "reader@example.test").await;
    let reviewed = token(&app, &f, id).await;
    app.post(send_url(&f, id, f.main))
        .acting_as(&f.owner)
        .json(confirmation(1, &reviewed))
        .await
        .assert_redirect();
    let message = refused("").await;
    assert!(message.contains("some issues record a send confirmation"), "{message}");
    assert!(recorded(id).await?.confirmed, "nothing was dropped");
    Ok(())
}

#[laravel::test]
async fn the_rollback_refuses_after_a_later_migration_or_when_not_recorded(_app: Application) -> laravel::Result<()> {
    let message = refused("INSERT INTO migrations(migration,batch) VALUES('2099_01_01_000000_later_step',999)").await;
    assert!(message.contains("a later migration is recorded"), "{message}");
    let message =
        refused("DELETE FROM migrations WHERE migration='2026_12_27_000000_newsletter_send_confirmation'").await;
    assert!(message.contains("not recorded as applied"), "{message}");
    Ok(())
}
