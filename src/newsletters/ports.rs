use std::future::Future;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryMode {
    Immediate,
    Queued,
}

pub struct OutboundMessage {
    pub recipient: String,
    pub subject: String,
    pub text: String,
    pub headers: Vec<(String, String)>,
    pub tags: Vec<(String, String)>,
}

pub struct MailReceipt {
    pub provider_message_id: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct MailError;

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
