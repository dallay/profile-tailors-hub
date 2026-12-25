//! Tenant-scoped dashboard queries, separate from workspace mutations.

use laravel::db::{self, FromRow, Transaction};
use serde::Serialize;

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
        // Workspace mutations acquire the same row lock first. Authorization and tenant
        // reads cannot straddle a concurrent membership removal, archive or deletion.
        let visible = tx
            .query("SELECT id FROM workspaces WHERE id=$1 AND archived_at IS NULL FOR UPDATE")
            .bind(workspace_id)
            .select_one()
            .await?;
        if visible.is_none() {
            return Ok(None);
        }

        let role = tx
            .query("SELECT role FROM workspace_memberships WHERE workspace_id=$1 AND user_id=$2")
            .bind(workspace_id)
            .bind(actor)
            .select_one()
            .await?
            .map(|row| row.try_get::<String>("role"))
            .transpose()?;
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
