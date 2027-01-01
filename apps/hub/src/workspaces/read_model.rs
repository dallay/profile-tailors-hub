//! Tenant-scoped dashboard queries, separate from workspace mutations.

use laravel::db::{self, FromRow, Transaction};
use serde::Serialize;

use crate::features::{self, Feature};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Overview {
    member_count: u64,
    pending_invites: Option<u64>,
    recent_activity: Vec<Activity>,
    suite: SuiteOverview,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SuiteOverview {
    attention: Vec<AttentionItem>,
    upcoming: Vec<UpcomingItem>,
    drafts: Vec<DraftSummary>,
    performance: Vec<ProductMetric>,
    quick_actions: Vec<QuickAction>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AttentionItem {
    id: String,
    product: &'static str,
    kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    network: Option<String>,
    count: i64,
    href: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UpcomingItem {
    id: String,
    product: &'static str,
    title: String,
    scheduled_at: i64,
    time_zone: Option<String>,
    href: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DraftSummary {
    id: String,
    product: &'static str,
    title: String,
    href: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProductMetric {
    id: &'static str,
    product: &'static str,
    value: i64,
    period: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct QuickAction {
    id: &'static str,
    product: &'static str,
    href: String,
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
struct Activity {
    event_id: uuid::Uuid,
    action: String,
    occurred_at: i64,
}

pub(crate) async fn overview(workspace_id: uuid::Uuid, actor: uuid::Uuid) -> laravel::Result<Option<Overview>> {
    db::transaction(async move |tx| {
        // Workspace mutations take exclusive locks first. A shared lock lets concurrent readers
        // coexist while membership removal, archive, or deletion still waits for active reads.
        let role = tx
            .query(
                "SELECT m.role FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id
                 WHERE w.id=$1 AND w.archived_at IS NULL AND m.user_id=$2 FOR SHARE OF w,m",
            )
            .bind(workspace_id)
            .bind(actor)
            .scalar::<String>()
            .await?;
        let now = laravel::now().timestamp().as_second();
        let pending_invites = match role.as_deref() {
            Some("owner") => Some(
                tx.query("SELECT COUNT(*) AS count FROM workspace_invitations WHERE workspace_id=$1 AND state='pending' AND expires_at>$2")
                    .bind(workspace_id)
                    .bind(now)
                    .scalar()
                    .await?
                    .unwrap_or_default(),
            ),
            Some("member") => None,
            _ => return Ok(None),
        };

        let member_count = tx
            .query("SELECT COUNT(*) AS count FROM workspace_memberships WHERE workspace_id=$1")
            .bind(workspace_id)
            .scalar()
            .await?
            .unwrap_or_default();
        let recent_activity = tx
            .query("SELECT id AS event_id,action,occurred_at FROM workspace_activity WHERE workspace_id=$1 ORDER BY workspace_activity.event_id DESC LIMIT 12")
            .bind(workspace_id)
            .select_as::<Activity>()
            .await?;
        let suite = suite_overview(tx, workspace_id, actor, now).await?;

        Ok(Some(Overview {
            member_count,
            pending_invites,
            recent_activity,
            suite,
        }))
    })
    .await
}

async fn suite_overview(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    actor: uuid::Uuid,
    now: i64,
) -> laravel::Result<SuiteOverview> {
    let enabled = features::enabled(Some(workspace)).await?;
    let social = crate::publishing::application::overview(tx, workspace, actor, now).await?;
    let newsletters = crate::newsletters::overview(tx, workspace, actor).await?;
    let links = crate::links::infrastructure::overview(tx, workspace, actor).await?;
    let mut suite = SuiteOverview {
        quick_actions: vec![
            QuickAction {
                id: "new-social-post",
                product: "social",
                href: format!("/w/{workspace}/publishing"),
            },
            QuickAction {
                id: "new-newsletter",
                product: "newsletters",
                href: format!("/w/{workspace}/newsletters"),
            },
            QuickAction {
                id: "create-link",
                product: "links",
                href: format!("/w/{workspace}/links"),
            },
            QuickAction {
                id: "open-feedback",
                product: "feedback",
                href: format!("/w/{workspace}/feedback"),
            },
        ],
        ..SuiteOverview::default()
    };

    for post in social.drafts {
        suite.drafts.push(DraftSummary {
            id: format!("social-{}", post.id),
            product: "social",
            title: preview(&post.body),
            href: format!("/w/{workspace}/publishing?network={}", post.network),
        });
    }
    for post in social.upcoming {
        if let Some(scheduled_at) = post.due_at {
            suite.upcoming.push(UpcomingItem {
                id: format!("social-{}-{}", post.network, post.id),
                product: "social",
                title: preview(&post.body),
                scheduled_at,
                time_zone: post.zone,
                href: format!("/w/{workspace}/publishing?network={}", post.network),
            });
        }
    }
    for item in social.attention {
        let Some(network @ ("linkedin" | "threads")) = item.network.as_deref() else {
            continue;
        };
        // Posts are listed one network at a time, so each network gets its own item and link.
        let (id, kind, network, href) = if item.state == "disconnected" {
            (
                format!("social-{network}-disconnected"),
                format!("{network}_disconnected"),
                None,
                format!("/w/{workspace}/publishing?network={network}"),
            )
        } else {
            (
                format!("social-{}-{network}", item.state),
                item.state,
                Some(network.to_owned()),
                format!("/w/{workspace}/publishing?view=attention&network={network}"),
            )
        };
        suite.attention.push(AttentionItem {
            id,
            product: "social",
            kind,
            network,
            count: item.count,
            href,
        });
    }
    for draft in newsletters.drafts {
        suite.drafts.push(DraftSummary {
            id: format!("newsletter-{}", draft.id),
            product: "newsletters",
            title: draft.subject,
            href: format!("/w/{workspace}/newsletters/campaigns/{}", draft.id),
        });
    }
    if newsletters.failed_deliveries > 0 {
        suite.attention.push(AttentionItem {
            id: "newsletters-failed".into(),
            product: "newsletters",
            kind: "failed".into(),
            network: None,
            count: newsletters.failed_deliveries,
            href: format!("/w/{workspace}/newsletters"),
        });
    }
    if newsletters.uncertain_deliveries > 0 {
        suite.attention.push(AttentionItem {
            id: "newsletters-uncertain".into(),
            product: "newsletters",
            kind: "uncertain".into(),
            network: None,
            count: newsletters.uncertain_deliveries,
            href: format!("/w/{workspace}/newsletters"),
        });
    }
    if social.published_last_7_days > 0 {
        suite.performance.push(ProductMetric {
            id: "social-published",
            product: "social",
            value: social.published_last_7_days,
            period: "last_7_days",
        });
    }
    if newsletters.campaign_count > 0 {
        suite.performance.push(ProductMetric {
            id: "newsletter-sent",
            product: "newsletters",
            value: newsletters.sent_deliveries,
            period: "all_time",
        });
    }
    if links.link_count > 0 {
        suite.performance.push(ProductMetric {
            id: "links-clicks",
            product: "links",
            value: links.clicks,
            period: "all_time",
        });
    }

    // A product that is off answers 404, so nothing here may link to it.
    let is_on = |product: &str| Feature::parse(product).is_some_and(|feature| enabled.has(feature));
    suite.attention.retain(|item| is_on(item.product));
    suite.upcoming.retain(|item| is_on(item.product));
    suite.drafts.retain(|item| is_on(item.product));
    suite.performance.retain(|metric| is_on(metric.product));
    suite.quick_actions.retain(|action| is_on(action.product));
    Ok(suite)
}

fn preview(value: &str) -> String {
    let mut characters = value.chars();
    let mut preview = characters.by_ref().take(120).collect::<String>();
    if characters.next().is_some() {
        preview.push('…');
    }
    preview
}

#[cfg(test)]
mod read_lock_tests {
    //! Real PostgreSQL row-lock regression tests for shared workspace locks across dashboard,
    //! newsletters, links, and background newsletter delivery workers.
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    use laravel::{db, testing::prelude::*};
    use links_core::{application::LinkStore, domain::LinkChange, infrastructure::PostgresLinkStore};
    use tokio_postgres::{Client, NoTls, error::SqlState};

    use crate::newsletters::{
        self, ListInput,
        ports::{DeliveryMode, MailError, MailReceipt, Mailer, OutboundMessage},
    };

    #[derive(Default)]
    struct CountingMailer {
        sent: Arc<AtomicUsize>,
    }

    impl Mailer for CountingMailer {
        async fn deliver(&self, message: OutboundMessage, _mode: DeliveryMode) -> Result<MailReceipt, MailError> {
            self.sent.fetch_add(1, Ordering::SeqCst);
            Ok(MailReceipt {
                provider_message_id: Some(format!("msg-{}", message.idempotency_key)),
            })
        }
    }

    const FIXTURE: &str = "
    WITH people AS (
        INSERT INTO users(name,email,password) VALUES
            ('Shared Owner','shared-read-owner@example.test','unused'),
            ('Shared Member','shared-read-member@example.test','unused')
        RETURNING id,email
    ), ws AS (
        INSERT INTO workspaces(name) VALUES ('Shared Read Lock WS') RETURNING id
    ), memberships AS (
        INSERT INTO workspace_memberships(workspace_id,user_id,role)
        SELECT ws.id, people.id,
               CASE WHEN people.email='shared-read-owner@example.test' THEN 'owner' ELSE 'member' END
        FROM ws CROSS JOIN people
    ), pub AS (
        INSERT INTO newsletter_publications(workspace_id,name,created_at,updated_at)
        SELECT ws.id, 'Main publication', 1, 1 FROM ws RETURNING id
    ), sub AS (
        INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status)
        SELECT ws.id, pub.id, 'shared-read-sub@example.test', 'Signup form', 1, 'subscribed'
        FROM ws, pub RETURNING id
    ), queued AS (
        INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,state,created_at,updated_at)
        SELECT ws.id, pub.id, 'Queued issue', 'Hello world', 'queued', 1, 1
        FROM ws, pub RETURNING id
    ), draft AS (
        INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,state,created_at,updated_at)
        SELECT ws.id, pub.id, 'Draft issue', 'Draft body', 'draft', 1, 1
        FROM ws, pub RETURNING id
    ), delivery AS (
        INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,publication_id,state)
        SELECT queued.id, sub.id, pub.id, 'pending' FROM queued, sub, pub
    )
    SELECT
        (SELECT id::text FROM ws),
        (SELECT id::text FROM people WHERE email='shared-read-owner@example.test'),
        (SELECT id::text FROM people WHERE email='shared-read-member@example.test'),
        (SELECT id::text FROM draft)";

    const CLEANUP: &str = "
    DELETE FROM workspaces WHERE name='Shared Read Lock WS';
    DELETE FROM users WHERE email IN ('shared-read-owner@example.test','shared-read-member@example.test')";

    fn failure(error: impl std::fmt::Display) -> laravel::Error {
        laravel::Error::msg(error.to_string())
    }

    async fn session(app: &Application) -> laravel::Result<Client> {
        let name = db::query!("SELECT current_database()")
            .scalar::<String>()
            .await?
            .expect("test database");
        let urls = app.config().section::<crate::config::services::TestDatabaseUrls>();
        let mut url = url::Url::parse(urls.database_url.as_ref().expect("test database URL")).map_err(failure)?;
        url.set_path(&format!("/{name}"));
        let (client, connection) = tokio_postgres::connect(url.as_str(), NoTls).await.map_err(failure)?;
        tokio::spawn(async move {
            let _ = connection.await;
        });
        Ok(client)
    }

    async fn check_lock(reader: &Client, sql: &str) -> laravel::Result<()> {
        match reader.batch_execute(sql).await {
            Err(error) if error.code() == Some(&SqlState::LOCK_NOT_AVAILABLE) => Ok(()),
            Err(error) => Err(failure(error)),
            Ok(()) => Err(laravel::Error::msg("read did not hold the expected row lock")),
        }
    }

    async fn check_concurrent_reads_and_delivery(
        reader: &Client,
        workspace: uuid::Uuid,
        owner: uuid::Uuid,
        member: uuid::Uuid,
        draft: uuid::Uuid,
    ) -> laravel::Result<()> {
        // Hold an open shared read transaction on the workspace and owner membership.
        reader
            .batch_execute(&format!(
                "BEGIN; SELECT w.id FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id
                 WHERE w.id='{workspace}' AND m.user_id='{owner}' FOR SHARE OF w,m"
            ))
            .await
            .map_err(failure)?;

        db::query!("SET LOCAL lock_timeout='500ms'").statement().await?;

        // 1. All read-only workspace, newsletter, and links queries coexist without blocking.
        let overview = super::overview(workspace, member).await?;
        assert!(overview.is_some(), "dashboard overview must succeed under FOR SHARE");

        let _ = newsletters::list(ListInput {
            workspace,
            user: member,
            publication_id: None,
            segment_id: None,
            sequence_id: None,
            tab: "issues",
            subscribers_page: 1,
            campaigns_page: 1,
        })
        .await?;
        let _ = newsletters::campaign(workspace, member, draft, None).await?;
        let _ = newsletters::campaign_review(workspace, member, draft, None).await?;
        let _ = PostgresLinkStore.list(workspace, member).await?;

        // 2. Delivery worker claims and sends without skipping or FinalGate::Contended retries.
        let mailer = CountingMailer::default();
        let claimed = newsletters::delivery::deliver_one_with(&mailer).await?;
        assert!(
            claimed,
            "delivery worker must not skip workspace locked FOR SHARE by a reader"
        );
        assert_eq!(
            mailer.sent.load(Ordering::SeqCst),
            1,
            "delivery worker must complete without contention retries"
        );

        // 3. Write paths still require FOR UPDATE and time out while the reader holds FOR SHARE.
        let link_write = PostgresLinkStore
            .save(workspace, member, None, |_| {
                Ok(LinkChange::Create {
                    slug: "blocked-link".to_owned(),
                    destination: "https://example.test".to_owned(),
                    expires_at: None,
                    collection_id: None,
                    created_at: 1,
                })
            })
            .await;
        match link_write {
            Err(error) if error.to_string().contains("lock timeout") => {}
            Err(error) => return Err(error),
            Ok(_) => {
                return Err(laravel::Error::msg(
                    "PostgresLinkStore::save did not request FOR UPDATE",
                ));
            }
        }

        let newsletter_write = newsletters::save(
            workspace,
            member,
            None,
            None,
            serde_json::from_value(serde_json::json!({"subject": "Blocked", "body": "Body"})).expect("draft"),
        )
        .await;
        match newsletter_write {
            Err(error) if error.to_string().contains("lock timeout") => {}
            Err(error) => return Err(error),
            Ok(()) => {
                return Err(laravel::Error::msg("newsletters::save did not request FOR UPDATE"));
            }
        }

        // 4. End the external reader; the app's transaction still holds FOR SHARE on the workspace
        //    and member rows, so an exclusive workspace archive lock must still wait (fail NOWAIT).
        reader.batch_execute("COMMIT").await.map_err(failure)?;
        check_lock(
            reader,
            &format!("SELECT id FROM workspaces WHERE id='{workspace}' FOR UPDATE NOWAIT"),
        )
        .await?;
        check_lock(
            reader,
            &format!(
                "SELECT user_id FROM workspace_memberships WHERE workspace_id='{workspace}' AND user_id='{member}' FOR UPDATE NOWAIT"
            ),
        )
        .await?;
        Ok(())
    }

    #[laravel::test(app = crate::testing::create)]
    async fn workspace_reads_and_delivery_worker_share_locks_while_archive_waits(
        app: Application,
    ) -> laravel::Result<()> {
        let reader = session(&app).await?;
        reader
            .batch_execute("SET lock_timeout='500ms'")
            .await
            .map_err(failure)?;
        let row = reader.query_one(FIXTURE, &[]).await.map_err(failure)?;
        let parse_uuid = |idx: usize| uuid::Uuid::parse_str(&row.get::<_, String>(idx)).expect("fixture uuid");
        let workspace = parse_uuid(0);
        let owner = parse_uuid(1);
        let member = parse_uuid(2);
        let draft = parse_uuid(3);

        // Deliberately roll back the nested savepoint to release all row locks before the external
        // connection archives and cleans up the committed fixture.
        let mut outcome = None;
        let rollback: laravel::Result<()> = db::transaction(async |_tx| {
            outcome = Some(check_concurrent_reads_and_delivery(&reader, workspace, owner, member, draft).await);
            Err(laravel::Error::msg("release test read locks"))
        })
        .await;
        let _ = reader.batch_execute("ROLLBACK").await;
        let outcome = outcome.ok_or_else(|| laravel::Error::msg(format!("checks did not run: {rollback:?}")))?;

        // Once the read transaction ends, archiving the workspace succeeds and blocks later reads.
        let after_archive = async {
            reader
                .batch_execute(&format!(
                    "UPDATE workspaces SET archived_at=1, archived_by='{owner}' WHERE id='{workspace}'"
                ))
                .await
                .map_err(failure)?;
            assert!(
                super::overview(workspace, member).await?.is_none(),
                "archived workspace overview must return None"
            );
            let newsletter_res = newsletters::campaign(workspace, member, draft, None).await;
            assert!(
                matches!(newsletter_res, Err(error) if error.status().as_u16() == 404),
                "archived workspace newsletter read must return 404"
            );
            let links_res = PostgresLinkStore.list(workspace, member).await;
            assert!(
                matches!(links_res, Err(error) if error.status().as_u16() == 404),
                "archived workspace links read must return 404"
            );
            Ok::<(), laravel::Error>(())
        }
        .await;

        reader.batch_execute(CLEANUP).await.map_err(failure)?;
        outcome?;
        after_archive
    }
}
