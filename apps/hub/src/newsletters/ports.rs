use std::future::Future;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryMode {
    Immediate,
    Queued,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OutboundMessage {
    pub workspace_id: uuid::Uuid,
    pub publication_id: uuid::Uuid,
    pub idempotency_key: String,
    pub from_name: Option<String>,
    pub from_email: Option<String>,
    pub sender_domain_verified: bool,
    pub recipient: String,
    pub subject: String,
    pub text: String,
    pub headers: Vec<(String, String)>,
    pub tags: Vec<(String, String)>,
}

pub struct MailReceipt {
    pub provider_message_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MailError {
    Rejected,
    Ambiguous,
    RateLimited { retry_after_seconds: Option<i64> },
}

pub trait Mailer: Send + Sync {
    fn deliver(
        &self,
        message: OutboundMessage,
        mode: DeliveryMode,
    ) -> impl Future<Output = Result<MailReceipt, MailError>> + Send;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BounceKind {
    Permanent,
    Temporary,
    Undetermined,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryOutcome {
    Accepted,
    Delivered,
    Bounced(BounceKind),
    Complained,
}

impl DeliveryOutcome {
    pub fn label(self) -> &'static str {
        match self {
            Self::Accepted => "sent",
            Self::Delivered => "delivered",
            Self::Bounced(BounceKind::Permanent) => "bounced",
            Self::Bounced(BounceKind::Temporary) => "bounced_temporary",
            Self::Bounced(BounceKind::Undetermined) => "bounced_undetermined",
            Self::Bounced(BounceKind::Unknown) => "bounced_unknown",
            Self::Complained => "complained",
        }
    }

    pub fn rank(self) -> u8 {
        match self {
            Self::Accepted => 1,
            Self::Bounced(BounceKind::Temporary | BounceKind::Undetermined | BounceKind::Unknown) => 2,
            Self::Delivered => 3,
            Self::Bounced(BounceKind::Permanent) => 4,
            Self::Complained => 5,
        }
    }

    pub fn state(self) -> &'static str {
        match self {
            Self::Bounced(BounceKind::Permanent) | Self::Complained => "suppressed",
            Self::Bounced(BounceKind::Temporary | BounceKind::Undetermined | BounceKind::Unknown) => "failed",
            Self::Accepted | Self::Delivered => "sent",
        }
    }

    pub fn suppresses(self) -> bool {
        matches!(self, Self::Bounced(BounceKind::Permanent) | Self::Complained)
    }
}

pub struct DeliveryEvent {
    pub event_id: String,
    pub message_id: String,
    pub recipient: String,
    pub delivery_reference: Option<String>,
    pub confirmation_message: bool,
    pub outcome: DeliveryOutcome,
}

pub struct WebhookEnvelope<'a> {
    pub event_id: &'a str,
    pub timestamp: &'a str,
    pub signature: &'a str,
    pub payload: &'a [u8],
    pub received_at: i64,
}

pub enum DecodedWebhook {
    Ignore,
    Event(DeliveryEvent),
}

#[derive(Debug, Clone, Copy)]
pub enum WebhookDecodeError {
    InvalidSignature,
    InvalidPayload,
}

pub trait WebhookDecoder: Send + Sync {
    fn decode(&self, envelope: WebhookEnvelope<'_>) -> Result<DecodedWebhook, WebhookDecodeError>;
}

/// The provider-independent snapshot needed to identify an outbound message.
#[derive(Debug, Clone)]
pub struct ProviderMessage {
    pub id: String,
    pub recipients: Vec<String>,
    pub delivery_reference: Option<String>,
    pub outcome: Option<DeliveryOutcome>,
}
#[derive(Debug, Clone)]
pub struct ProviderSummary {
    pub id: String,
    pub recipients: Vec<String>,
}
pub struct ProviderPage {
    pub messages: Vec<ProviderSummary>,
    pub has_more: bool,
}
#[derive(Debug, Clone, Copy)]
pub struct ProviderLookupError;
pub trait DeliveryLookup: Send + Sync {
    fn page(&self, after: Option<&str>) -> impl Future<Output = Result<ProviderPage, ProviderLookupError>> + Send;
    fn retrieve(&self, id: &str) -> impl Future<Output = Result<ProviderMessage, ProviderLookupError>> + Send;
}

#[derive(Debug, Clone)]
pub struct ReconciliationItem {
    pub campaign: uuid::Uuid,
    pub subscriber: uuid::Uuid,
    pub recipient: String,
    pub reference: Option<String>,
    pub message_id: Option<String>,
    pub cursor: Option<String>,
    pub cursor_history: String,
    pub matched_id: Option<String>,
    pub ambiguous: bool,
    pub complete: bool,
}
pub trait ReconciliationStore: Send + Sync {
    type Error;
    fn pending(&self) -> impl Future<Output = Result<Vec<ReconciliationItem>, Self::Error>> + Send;
    /// Update progress only if the loaded snapshot is still current and uncertain.
    fn advance(
        &self,
        before: &ReconciliationItem,
        after: &ReconciliationItem,
    ) -> impl Future<Output = Result<bool, Self::Error>> + Send;
    fn apply(&self, event: DeliveryEvent) -> impl Future<Output = Result<(), Self::Error>> + Send;
}
