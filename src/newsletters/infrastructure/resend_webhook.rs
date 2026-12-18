use base64::{Engine, engine::general_purpose::STANDARD};
use hmac::{Hmac, KeyInit, Mac};
use laravel::http::{IntoResponse, Json, Request, Response};
use serde::Deserialize;
use sha2::Sha256;

use crate::{
    config::services::ResendWebhook,
    newsletters::ports::{
        BounceKind, DecodedWebhook, DeliveryEvent, DeliveryOutcome, WebhookDecodeError, WebhookDecoder, WebhookEnvelope,
    },
};

pub(crate) struct ResendWebhookDecoder {
    secret: String,
}

#[derive(Deserialize)]
struct ResendEventType {
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Deserialize)]
struct ResendEvent {
    #[serde(rename = "type")]
    kind: String,
    data: ResendData,
}

#[derive(Deserialize)]
struct ResendData {
    email_id: String,
    to: Vec<String>,
    #[serde(default)]
    tags: serde_json::Value,
    #[serde(default)]
    bounce: Option<ResendBounce>,
}

#[derive(Deserialize)]
struct ResendBounce {
    #[serde(rename = "type")]
    kind: Option<String>,
}

impl WebhookDecoder for ResendWebhookDecoder {
    fn decode(&self, envelope: WebhookEnvelope<'_>) -> Result<DecodedWebhook, WebhookDecodeError> {
        if !verify(
            &self.secret,
            envelope.event_id,
            envelope.timestamp,
            envelope.signature,
            envelope.payload,
            envelope.received_at,
        ) {
            return Err(WebhookDecodeError::InvalidSignature);
        }

        let event_type: ResendEventType =
            serde_json::from_slice(envelope.payload).map_err(|_| WebhookDecodeError::InvalidPayload)?;
        if !matches!(
            event_type.kind.as_str(),
            "email.sent" | "email.delivered" | "email.bounced" | "email.complained"
        ) {
            return Ok(DecodedWebhook::Ignore);
        }

        let event: ResendEvent =
            serde_json::from_slice(envelope.payload).map_err(|_| WebhookDecodeError::InvalidPayload)?;
        if event.data.email_id.is_empty() || event.data.email_id.len() > 128 || event.data.to.len() != 1 {
            return Err(WebhookDecodeError::InvalidPayload);
        }

        let outcome = match event.kind.as_str() {
            "email.sent" => DeliveryOutcome::Accepted,
            "email.delivered" => DeliveryOutcome::Delivered,
            "email.bounced" => DeliveryOutcome::Bounced(bounce_kind(event.data.bounce.as_ref())),
            "email.complained" => DeliveryOutcome::Complained,
            _ => unreachable!("supported event kinds are checked before decoding event data"),
        };

        let delivery_reference = delivery_reference(&event.data.tags);
        let recipient = event
            .data
            .to
            .into_iter()
            .next()
            .ok_or(WebhookDecodeError::InvalidPayload)?;

        Ok(DecodedWebhook::Event(DeliveryEvent {
            event_id: envelope.event_id.to_owned(),
            message_id: event.data.email_id,
            recipient,
            delivery_reference,
            confirmation_message: confirmation_message(&event.data.tags),
            outcome,
        }))
    }
}

pub(crate) async fn receive(request: Request) -> laravel::Result<Response> {
    let secret = laravel::config()
        .section::<ResendWebhook>()
        .secret
        .clone()
        .ok_or_else(|| laravel::abort(503))?;
    let event_id = request.header("svix-id").ok_or_else(|| laravel::abort(400))?;
    let timestamp = request.header("svix-timestamp").ok_or_else(|| laravel::abort(400))?;
    let signature = request.header("svix-signature").ok_or_else(|| laravel::abort(400))?;
    let payload = request.content().ok_or_else(|| laravel::abort(400))?;
    let decoder = ResendWebhookDecoder { secret };
    let decoded = decoder
        .decode(WebhookEnvelope {
            event_id,
            timestamp,
            signature,
            payload,
            received_at: laravel::now().timestamp().as_second(),
        })
        .map_err(|error| match error {
            WebhookDecodeError::InvalidSignature => laravel::abort(401),
            WebhookDecodeError::InvalidPayload => laravel::abort(400),
        })?;

    if let DecodedWebhook::Event(event) = decoded {
        super::super::webhook::process(event).await?;
    }

    Ok(Json(serde_json::json!({"accepted":true})).into_response())
}

fn verify(secret: &str, id: &str, timestamp: &str, signatures: &str, payload: &[u8], now: i64) -> bool {
    if id.is_empty()
        || id.len() > 128
        || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        || payload.len() > 65536
        || timestamp.len() > 20
    {
        return false;
    }
    let Ok(time) = timestamp.parse::<i64>() else {
        return false;
    };
    if now.abs_diff(time) > 300 {
        return false;
    }
    let Some(encoded) = secret.strip_prefix("whsec_") else {
        return false;
    };
    let Ok(key) = STANDARD.decode(encoded) else {
        return false;
    };
    if key.len() < 16 {
        return false;
    }
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(&key) else {
        return false;
    };
    mac.update(id.as_bytes());
    mac.update(b".");
    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(payload);
    signatures
        .split_whitespace()
        .filter_map(|signature| signature.strip_prefix("v1,"))
        .filter_map(|signature| STANDARD.decode(signature).ok())
        .any(|signature| mac.clone().verify_slice(&signature).is_ok())
}

fn delivery_reference(tags: &serde_json::Value) -> Option<String> {
    let reference = tags
        .get("newsletter_delivery")
        .and_then(serde_json::Value::as_str)
        .or_else(|| {
            tags.as_array()?
                .iter()
                .find(|tag| tag.get("name").and_then(serde_json::Value::as_str) == Some("newsletter_delivery"))?
                .get("value")?
                .as_str()
        })?;

    (reference.len() == 32 && reference.bytes().all(|byte| byte.is_ascii_hexdigit())).then(|| reference.to_owned())
}

fn confirmation_message(tags: &serde_json::Value) -> bool {
    tags.get("newsletter_confirmation")
        .and_then(serde_json::Value::as_str)
        .is_some_and(|value| value == "public_signup")
        || tags.as_array().is_some_and(|tags| {
            tags.iter().any(|tag| {
                tag.get("name").and_then(serde_json::Value::as_str) == Some("newsletter_confirmation")
                    && tag.get("value").and_then(serde_json::Value::as_str) == Some("public_signup")
            })
        })
}

fn bounce_kind(bounce: Option<&ResendBounce>) -> BounceKind {
    match bounce.and_then(|bounce| bounce.kind.as_deref()) {
        Some(value) if value.eq_ignore_ascii_case("Permanent") => BounceKind::Permanent,
        Some(value) if value.eq_ignore_ascii_case("Temporary") || value.eq_ignore_ascii_case("Transient") => {
            BounceKind::Temporary
        }
        Some(value) if value.eq_ignore_ascii_case("Undetermined") => BounceKind::Undetermined,
        _ => BounceKind::Unknown,
    }
}
