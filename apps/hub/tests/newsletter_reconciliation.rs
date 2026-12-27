use app::{
    models::User,
    newsletters::{
        infrastructure::reconciliation_store::PostgresReconciliationStore,
        ports::{
            DeliveryEvent, DeliveryLookup, DeliveryOutcome, ProviderLookupError, ProviderMessage, ProviderPage,
            ProviderSummary, ReconciliationStore,
        },
        reconciliation::reconcile_with,
    },
};
use laravel::{
    db::{self, col},
    testing::prelude::*,
};
use std::sync::atomic::{AtomicBool, Ordering};

mod newsletter_support;

struct FakeProvider {
    count: usize,
    matching: Vec<usize>,
    same_recipient: Vec<usize>,
    fail_page: AtomicBool,
    fail_detail: AtomicBool,
}
impl FakeProvider {
    fn new(count: usize, matching: Vec<usize>) -> Self {
        Self {
            count,
            matching,
            same_recipient: Vec::new(),
            fail_page: AtomicBool::new(false),
            fail_detail: AtomicBool::new(false),
        }
    }

    fn with_same_recipient(mut self, indices: Vec<usize>) -> Self {
        self.same_recipient = indices;
        self
    }
}
impl DeliveryLookup for FakeProvider {
    async fn page(&self, after: Option<&str>) -> Result<ProviderPage, ProviderLookupError> {
        if self.fail_page.swap(false, Ordering::SeqCst) {
            return Err(ProviderLookupError);
        }
        let start = after.map(|s| s.parse::<usize>().unwrap() + 1).unwrap_or(0);
        let end = (start + 100).min(self.count);
        Ok(ProviderPage {
            messages: (start..end)
                .map(|i| ProviderSummary {
                    id: i.to_string(),
                    recipients: vec![
                        if self.matching.contains(&i) || self.same_recipient.contains(&i) {
                            "person@example.test"
                        } else {
                            "else@example.test"
                        }
                        .into(),
                    ],
                })
                .collect(),
            has_more: end < self.count,
        })
    }
    async fn retrieve(&self, id: &str) -> Result<ProviderMessage, ProviderLookupError> {
        if self.fail_detail.swap(false, Ordering::SeqCst) {
            return Err(ProviderLookupError);
        }
        let i = id.parse::<usize>().unwrap();
        Ok(ProviderMessage {
            id: id.into(),
            recipients: vec!["person@example.test".into()],
            delivery_reference: if self.matching.contains(&i) {
                Some("unique-reference".into())
            } else if self.same_recipient.contains(&i) {
                Some("different-reference".into())
            } else {
                None
            },
            outcome: Some(DeliveryOutcome::Delivered),
        })
    }
}

struct CyclicProvider;

impl DeliveryLookup for CyclicProvider {
    async fn page(&self, after: Option<&str>) -> Result<ProviderPage, ProviderLookupError> {
        let id = match after {
            None | Some("cursor-b") => "cursor-a",
            Some("cursor-a") => "cursor-b",
            Some(_) => "cursor-a",
        };
        Ok(ProviderPage {
            messages: vec![ProviderSummary {
                id: id.to_owned(),
                recipients: vec!["person@example.test".to_owned()],
            }],
            has_more: true,
        })
    }

    async fn retrieve(&self, id: &str) -> Result<ProviderMessage, ProviderLookupError> {
        Ok(ProviderMessage {
            id: id.to_owned(),
            recipients: vec!["person@example.test".to_owned()],
            delivery_reference: Some("different-reference".to_owned()),
            outcome: Some(DeliveryOutcome::Delivered),
        })
    }
}

struct EmptyMoreProvider;

impl DeliveryLookup for EmptyMoreProvider {
    async fn page(&self, _: Option<&str>) -> Result<ProviderPage, ProviderLookupError> {
        Ok(ProviderPage {
            messages: Vec::new(),
            has_more: true,
        })
    }

    async fn retrieve(&self, _: &str) -> Result<ProviderMessage, ProviderLookupError> {
        Err(ProviderLookupError)
    }
}

async fn setup(app: &Application) -> laravel::Result<uuid::Uuid> {
    let owner = User::factory().create().await?;
    app.post(app::routes::web::urls::create_workspace()?)
        .acting_as(&owner)
        .json(json!({"name":"Reconciliation"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Reconciliation"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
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
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let review = newsletter_support::review_token(app, &owner, workspace, campaign)
        .await
        .expect("an owner gets a review token");
    app.post(app::routes::web::urls::newsletter_campaign_send(workspace, campaign)?)
        .acting_as(&owner)
        .form([("revision", "1"), ("review", review.as_str()), ("acknowledged", "true")])
        .await
        .assert_redirect();
    db::transaction(async move |tx| {
        tx.query(
            "UPDATE newsletter_deliveries SET state='uncertain',provider_ref='unique-reference' WHERE campaign_id=$1",
        )
        .bind(campaign)
        .statement()
        .await?;
        Ok(())
    })
    .await?;
    Ok(campaign)
}
#[laravel::test(app = app::testing::create)]
async fn resumes_beyond_500_messages_and_recovers_page_errors(app: Application) -> laravel::Result<()> {
    let campaign = setup(&app).await?;
    let provider = FakeProvider::new(650, vec![620]);
    let store = PostgresReconciliationStore;
    for _ in 0..5 {
        reconcile_with(&store, &provider).await?;
    }
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"uncertain","reconciliation_cursor":"499"}),
    )
    .await;
    provider.fail_page.store(true, Ordering::SeqCst);
    reconcile_with(&store, &provider).await?;
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"uncertain","reconciliation_cursor":"499"}),
    )
    .await;
    reconcile_with(&store, &provider).await?;
    provider.fail_detail.store(true, Ordering::SeqCst);
    reconcile_with(&store, &provider).await?;
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"uncertain","reconciliation_cursor":"619"}),
    )
    .await;
    reconcile_with(&store, &provider).await?;
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"sent","provider_message_id":"620","provider_outcome":"delivered"}),
    )
    .await;
    reconcile_with(&store, &provider).await?;
    app.assert_database_count("newsletter_provider_events", 1).await;
    Ok(())
}
#[laravel::test(app = app::testing::create)]
async fn ambiguous_matches_across_pages_stay_uncertain(app: Application) -> laravel::Result<()> {
    let campaign = setup(&app).await?;
    let provider = FakeProvider::new(201, vec![20, 150]);
    let store = PostgresReconciliationStore;
    for _ in 0..4 {
        reconcile_with(&store, &provider).await?;
    }
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"uncertain","reconciliation_ambiguous":true}),
    )
    .await;
    app.assert_database_count("newsletter_provider_events", 0).await;
    Ok(())
}

#[laravel::test(app = app::testing::create)]
async fn same_recipient_with_a_different_reference_is_skipped_before_a_match(app: Application) -> laravel::Result<()> {
    let campaign = setup(&app).await?;
    let provider = FakeProvider::new(2, vec![1]).with_same_recipient(vec![0]);
    reconcile_with(&PostgresReconciliationStore, &provider).await?;

    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"sent","provider_message_id":"1","provider_outcome":"delivered"}),
    )
    .await;
    app.assert_database_count("newsletter_provider_events", 1).await;
    Ok(())
}

#[laravel::test(app = app::testing::create)]
async fn known_message_id_does_not_override_a_different_delivery_reference(app: Application) -> laravel::Result<()> {
    let campaign = setup(&app).await?;
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_deliveries SET provider_message_id='0' WHERE campaign_id=$1")
            .bind(campaign)
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    let provider = FakeProvider::new(1, vec![]).with_same_recipient(vec![0]);
    reconcile_with(&PostgresReconciliationStore, &provider).await?;

    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"uncertain","provider_message_id":"0","provider_outcome":null}),
    )
    .await;
    app.assert_database_count("newsletter_provider_events", 0).await;
    Ok(())
}

#[laravel::test(app = app::testing::create)]
async fn multi_page_cursor_cycle_becomes_ambiguous(app: Application) -> laravel::Result<()> {
    let campaign = setup(&app).await?;
    let provider = CyclicProvider;
    for _ in 0..4 {
        reconcile_with(&PostgresReconciliationStore, &provider).await?;
    }

    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"uncertain","reconciliation_ambiguous":true,"reconciliation_complete":false}),
    )
    .await;
    app.assert_database_count("newsletter_provider_events", 0).await;
    Ok(())
}

#[laravel::test(app = app::testing::create)]
async fn empty_page_with_more_becomes_ambiguous(app: Application) -> laravel::Result<()> {
    let campaign = setup(&app).await?;
    reconcile_with(&PostgresReconciliationStore, &EmptyMoreProvider).await?;

    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"uncertain","reconciliation_ambiguous":true,"reconciliation_complete":false}),
    )
    .await;
    app.assert_database_count("newsletter_provider_events", 0).await;
    Ok(())
}

#[laravel::test(app = app::testing::create)]
async fn clean_unmatched_scan_resets_cursor_history_before_next_scan(app: Application) -> laravel::Result<()> {
    let campaign = setup(&app).await?;
    let provider = FakeProvider::new(101, vec![]);
    let store = PostgresReconciliationStore;

    reconcile_with(&store, &provider).await?;
    reconcile_with(&store, &provider).await?;
    reconcile_with(&store, &provider).await?;
    reconcile_with(&store, &provider).await?;

    app.assert_database_has(
        "newsletter_deliveries",
        json!({
            "campaign_id":campaign,
            "state":"uncertain",
            "reconciliation_cursor":null,
            "reconciliation_cursor_history":"",
            "reconciliation_ambiguous":false,
            "reconciliation_complete":false,
        }),
    )
    .await;
    app.assert_database_count("newsletter_provider_events", 0).await;
    Ok(())
}

#[laravel::test(app = app::testing::create)]
async fn stale_reconciliation_does_not_restore_released_complaint_suppression(app: Application) -> laravel::Result<()> {
    let campaign = setup(&app).await?;
    let subscriber = db::table("newsletter_deliveries")
        .filter(col("campaign_id").eq(campaign))
        .value::<uuid::Uuid>("subscriber_id")
        .await?
        .unwrap();
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_deliveries SET state='suppressed',provider_message_id='message-1',provider_outcome='complained' WHERE campaign_id=$1")
            .bind(campaign)
            .statement()
            .await?;
        tx.query("UPDATE newsletter_subscribers SET status='subscribed',unsubscribed_at=NULL WHERE id=$1")
            .bind(subscriber)
            .statement()
            .await?;
        Ok(())
    })
    .await?;

    PostgresReconciliationStore
        .apply(DeliveryEvent {
            event_id: "reconciliation:released-complaint".to_owned(),
            message_id: "message-1".to_owned(),
            recipient: "person@example.test".to_owned(),
            delivery_reference: Some("unique-reference".to_owned()),
            confirmation_message: false,
            outcome: DeliveryOutcome::Complained,
        })
        .await?;

    app.assert_database_has("newsletter_subscribers", json!({"id":subscriber,"status":"subscribed"}))
        .await;
    app.assert_database_count("newsletter_global_suppressions", 0).await;
    app.assert_database_count("newsletter_provider_suppressions", 0).await;
    let suppression_events: i64 = db::transaction(async |tx| {
        tx.query("SELECT COUNT(*) FROM outbox_events WHERE kind='workspaces.changed.v1' AND payload->>'action'='newsletter_provider_suppression'")
            .scalar()
            .await
    })
    .await?
    .unwrap_or_default();
    assert_eq!(suppression_events, 0);
    Ok(())
}

#[laravel::test(app = app::testing::create)]
async fn stale_orphan_reconciliation_does_not_restore_released_suppression(app: Application) -> laravel::Result<()> {
    let campaign = setup(&app).await?;
    let (workspace, subscriber) = db::transaction(async move |tx| {
        let row = tx
            .query("SELECT c.workspace_id,d.subscriber_id FROM newsletter_campaigns c JOIN newsletter_deliveries d ON d.campaign_id=c.id WHERE c.id=$1")
            .bind(campaign)
            .select_one()
            .await?
            .unwrap();
        Ok((row.try_get::<uuid::Uuid>("workspace_id")?, row.try_get::<uuid::Uuid>("subscriber_id")?))
    })
    .await?;
    let recipient = laravel::crypt::encrypt("person@example.test".to_owned())?;
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_deliveries SET state='suppressed',provider_message_id='message-1',provider_outcome='complained' WHERE campaign_id=$1")
            .bind(campaign)
            .statement()
            .await?;
        tx.query("INSERT INTO newsletter_delivery_correlations(provider_ref,recipient_encrypted,provider_message_id,provider_outcome) VALUES('unique-reference',$1,'message-1','complained')")
            .bind(recipient)
            .statement()
            .await?;
        tx.query("DELETE FROM workspaces WHERE id=$1")
            .bind(workspace)
            .statement()
            .await?;
        Ok(())
    })
    .await?;

    PostgresReconciliationStore
        .apply(DeliveryEvent {
            event_id: "reconciliation:orphan-released-complaint".to_owned(),
            message_id: "message-1".to_owned(),
            recipient: "person@example.test".to_owned(),
            delivery_reference: Some("unique-reference".to_owned()),
            confirmation_message: false,
            outcome: DeliveryOutcome::Complained,
        })
        .await?;

    app.assert_database_count("newsletter_global_suppressions", 0).await;
    app.assert_database_count("newsletter_provider_suppressions", 0).await;
    let subscriber_count = db::table("newsletter_subscribers")
        .filter(col("id").eq(subscriber))
        .count()
        .await?;
    assert_eq!(subscriber_count, 0);
    Ok(())
}

#[laravel::test(app = app::testing::create)]
async fn concurrent_delivery_update_does_not_restore_stale_progress(app: Application) -> laravel::Result<()> {
    let campaign = setup(&app).await?;
    let store = PostgresReconciliationStore;
    let item = store.pending().await?.remove(0);
    let mut next = item.clone();
    next.cursor = Some("99".into());
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_deliveries SET state='sent' WHERE campaign_id=$1")
            .bind(campaign)
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    assert!(!store.advance(&item, &next).await?);
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"sent","reconciliation_cursor":null}),
    )
    .await;
    Ok(())
}
