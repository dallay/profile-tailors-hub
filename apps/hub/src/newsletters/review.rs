//! The server's review of a draft before it is sent (`docs/architecture/newsletter-send-confirmation.md`).
//! The same blockers are checked again when the owner confirms, and the confirmation must carry
//! the sealed record of what the review showed, so a send can't go out under a sender or to an
//! audience the owner never saw.

use super::senders::{self, Sender};
use laravel::{db::Transaction, validation::InvalidInput};
use serde::{Deserialize, Serialize};

/// The audience a confirmed issue is sent to, recorded by name with the confirmation.
pub(crate) const AUDIENCE_RULE: &str = "publication_subscribed_not_suppressed";

/// Close to the 100 KB limit; some mail apps clip a message of about that size.
const LARGE_BYTES: usize = 90_000;

/// How long a review stays valid for confirming; after that the owner opens it again.
const REVIEW_SECONDS: i64 = 3600;

const PURPOSE: &str = "newsletter-send-review";

/// One finding, with the step of the workflow that fixes it.
#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct Check {
    code: &'static str,
    step: &'static str,
}

#[derive(Serialize)]
pub(crate) struct Review {
    revision: i64,
    /// An estimate: subscribers can change before the owner confirms.
    recipients: i64,
    sender: Option<Sender>,
    blockers: Vec<Check>,
    recommendations: Vec<Check>,
    /// Evidence that this owner was shown this review; members, who can't send, get none.
    token: Option<String>,
}

/// The draft a review is for, and who is looking at it.
pub(crate) struct Subject {
    pub reviewer: uuid::Uuid,
    pub owner: bool,
    pub workspace: uuid::Uuid,
    pub publication: uuid::Uuid,
    pub campaign: uuid::Uuid,
    pub revision: i64,
}

/// The sender a review showed, compared field by field when the owner confirms.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct ShownSender {
    domain_id: uuid::Uuid,
    from_name: String,
    from_email: String,
}

impl From<&Sender> for ShownSender {
    fn from(sender: &Sender) -> Self {
        Self {
            domain_id: sender.domain_id,
            from_name: sender.from_name.clone(),
            from_email: sender.from_email.clone(),
        }
    }
}

/// What a review showed, sealed with the application key so a caller can neither forge nor
/// alter it. The server never takes the sender, audience or count from the request itself.
#[derive(Serialize, Deserialize)]
struct Shown {
    purpose: String,
    reviewer: uuid::Uuid,
    workspace: uuid::Uuid,
    publication: uuid::Uuid,
    campaign: uuid::Uuid,
    revision: i64,
    sender: Option<ShownSender>,
    audience_rule: String,
    recipients: i64,
    issued_at: i64,
}

/// Why a confirmation's review was not accepted.
#[derive(Debug, PartialEq)]
pub(crate) enum Stale {
    /// No review, or not one this server issued to this owner for this draft.
    Missing,
    /// A genuine review that no longer describes the send: expired, the revision or the sender
    /// changed, or more people would receive it than it showed.
    Outdated,
}

impl From<Stale> for laravel::Error {
    fn from(stale: Stale) -> Self {
        match stale {
            Stale::Missing => InvalidInput::new()
                .with("review", "Open the review and confirm it before sending.")
                .into(),
            Stale::Outdated => laravel::abort(409),
        }
    }
}

/// Checks that the review being confirmed is genuine, the confirming owner's, for this draft and
/// revision, still fresh, and still shows the current sender. Returns the recipient count it
/// showed, which the confirmation may not exceed.
pub(crate) fn verify(token: Option<&str>, subject: &Subject, sender: Option<&Sender>) -> Result<i64, Stale> {
    let shown: Shown = token
        .and_then(|token| laravel::crypt::decrypt(token).ok())
        .ok_or(Stale::Missing)?;
    if shown.purpose != PURPOSE
        || shown.reviewer != subject.reviewer
        || shown.workspace != subject.workspace
        || shown.publication != subject.publication
        || shown.campaign != subject.campaign
    {
        return Err(Stale::Missing);
    }
    let age = laravel::now().timestamp().as_second() - shown.issued_at;
    if shown.revision != subject.revision
        || shown.audience_rule != AUDIENCE_RULE
        || !(0..=REVIEW_SECONDS).contains(&age)
        || shown.sender != sender.map(ShownSender::from)
    {
        return Err(Stale::Outdated);
    }
    Ok(shown.recipients)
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

pub(crate) async fn review(tx: &mut Transaction<'_>, subject: &Subject, bytes: usize) -> laravel::Result<Review> {
    let recipients = recipients(tx, subject.workspace, subject.publication).await?;
    let sender = senders::get(tx, subject.publication).await?;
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
    let token = if subject.owner {
        Some(laravel::crypt::encrypt(Shown {
            purpose: PURPOSE.to_owned(),
            reviewer: subject.reviewer,
            workspace: subject.workspace,
            publication: subject.publication,
            campaign: subject.campaign,
            revision: subject.revision,
            sender: sender.as_ref().map(ShownSender::from),
            audience_rule: AUDIENCE_RULE.to_owned(),
            recipients,
            issued_at: laravel::now().timestamp().as_second(),
        })?)
    } else {
        None
    };
    Ok(Review {
        revision: subject.revision,
        recipients,
        sender,
        blockers,
        recommendations,
        token,
    })
}
