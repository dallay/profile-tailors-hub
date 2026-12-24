//! The server's review of a draft before it is sent (`docs/architecture/newsletter-send-confirmation.md`).
//! The same blockers are checked again when the owner confirms, so the page is only a convenience.

use super::senders::{self, Sender};
use laravel::{db::Transaction, validation::InvalidInput};
use serde::Serialize;

/// The audience a confirmed issue is sent to, recorded by name with the confirmation.
pub(crate) const AUDIENCE_RULE: &str = "publication_subscribed_not_suppressed";

/// Close to the 100 KB limit; some mail apps clip a message of about that size.
const LARGE_BYTES: usize = 90_000;

/// One finding, with the step of the workflow that fixes it.
#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct Check {
    code: &'static str,
    step: &'static str,
}

#[derive(Serialize)]
pub(crate) struct Review {
    revision: i64,
    recipients: i64,
    sender: Option<Sender>,
    blockers: Vec<Check>,
    recommendations: Vec<Check>,
}

/// How many deliveries confirming would insert now, by the same rule as `insert_deliveries`.
async fn recipients(tx: &mut Transaction<'_>, workspace: uuid::Uuid, publication: uuid::Uuid) -> laravel::Result<i64> {
    Ok(tx
        .query("SELECT count(*) FROM newsletter_subscribers s WHERE s.workspace_id=$1 AND s.publication_id=$2 AND s.status='subscribed' AND NOT EXISTS (SELECT 1 FROM newsletter_global_suppressions g WHERE g.email=s.email)")
        .bind(workspace)
        .bind(publication)
        .scalar::<i64>()
        .await?
        .unwrap_or(0))
}

/// Inserts one delivery per recipient and returns how many there are.
pub(crate) async fn insert_deliveries(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    publication: uuid::Uuid,
    campaign: uuid::Uuid,
) -> laravel::Result<u64> {
    Ok(tx
        .query("INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,publication_id) SELECT $1,s.id,s.publication_id FROM newsletter_subscribers s WHERE s.workspace_id=$2 AND s.publication_id=$3 AND s.status='subscribed' AND NOT EXISTS (SELECT 1 FROM newsletter_global_suppressions g WHERE g.email=s.email)")
        .bind(campaign)
        .bind(workspace)
        .bind(publication)
        .statement()
        .await?
        .rows_affected())
}

/// A publication sender on an unverified domain would fail every delivery.
pub(crate) fn sender_blocked(sender: Option<&Sender>) -> bool {
    sender.is_some_and(|sender| sender.domain_status != "verified")
}

/// The refusal for a send that a blocker stops; the review page explains which one.
pub(crate) fn blocked() -> laravel::Error {
    InvalidInput::new()
        .with("review", "Resolve the review blockers before sending.")
        .into()
}

pub(crate) async fn review(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    publication: uuid::Uuid,
    revision: i64,
    bytes: usize,
) -> laravel::Result<Review> {
    let recipients = recipients(tx, workspace, publication).await?;
    let sender = senders::get(tx, publication).await?;
    let mut blockers = Vec::new();
    let mut recommendations = Vec::new();
    if recipients == 0 {
        blockers.push(Check {
            code: "no_recipients",
            step: "audience",
        });
    }
    if sender_blocked(sender.as_ref()) {
        blockers.push(Check {
            code: "sender_unverified",
            step: "sender",
        });
    }
    if sender.is_none() {
        recommendations.push(Check {
            code: "platform_sender",
            step: "sender",
        });
    }
    if bytes > LARGE_BYTES {
        recommendations.push(Check {
            code: "large_email",
            step: "content",
        });
    }
    Ok(Review {
        revision,
        recipients,
        sender,
        blockers,
        recommendations,
    })
}
