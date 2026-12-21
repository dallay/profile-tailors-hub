use laravel::{
    config::app::Environment,
    mail::{self, Message},
};
use std::time::UNIX_EPOCH;

use super::workspace_resend_transport::WorkspaceSendContext;
use crate::newsletters::ports::{DeliveryMode, MailError, MailReceipt, Mailer, OutboundMessage};
use crate::newsletters::providers;

pub(crate) struct LaravelMailer;

fn should_block_log_mailer(environment: Environment, mailer: &str) -> bool {
    environment != Environment::Testing && mailer == "log"
}

fn retry_after_seconds(value: &str, now: i64) -> Option<i64> {
    if let Ok(seconds) = value.trim().parse::<u64>() {
        return Some(i64::try_from(seconds).unwrap_or(i64::MAX));
    }
    let timestamp = httpdate::parse_http_date(value)
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_secs();
    Some(i64::try_from(timestamp).unwrap_or(i64::MAX).saturating_sub(now).max(0))
}

fn classify_error(error: &laravel::Error) -> MailError {
    let response = error.chain().find_map(|source| {
        source
            .downcast_ref::<laravel::http::client::Error>()
            .and_then(laravel::http::client::Error::response)
    });
    let Some(response) = response else {
        return MailError::Ambiguous;
    };
    if response.status().as_u16() == 429 {
        return MailError::RateLimited {
            retry_after_seconds: response
                .header("retry-after")
                .and_then(|value| retry_after_seconds(value, laravel::now().timestamp().as_second())),
        };
    }
    let status = response.status();
    if status.is_client_error() && !matches!(status.as_u16(), 408 | 409) {
        MailError::Rejected
    } else {
        MailError::Ambiguous
    }
}

impl Mailer for LaravelMailer {
    async fn deliver(&self, outbound: OutboundMessage, mode: DeliveryMode) -> Result<MailReceipt, MailError> {
        let config = laravel::config();
        let OutboundMessage {
            workspace_id,
            idempotency_key,
            from_name,
            from_email,
            sender_domain_verified,
            recipient,
            subject,
            text,
            headers,
            tags,
            ..
        } = outbound;
        let workspace_resend = providers::resend_configured(workspace_id)
            .await
            .map_err(|_| MailError::Ambiguous)?;
        if from_email.is_some() && (!workspace_resend || !sender_domain_verified) {
            return Err(MailError::Rejected);
        }
        if !workspace_resend && should_block_log_mailer(config.app.env.clone(), &config.mail.default) {
            return Err(MailError::Rejected);
        }
        let workspace_context = WorkspaceSendContext {
            workspace_id,
            idempotency_key,
            headers: headers.clone(),
            tags: tags.clone(),
        };
        let mut message = Message::new().subject(subject).text(text);
        if let Some(email) = from_email {
            message = if let Some(name) = from_name {
                message.from((email, name))
            } else {
                message.from(email)
            };
        }
        for (name, value) in headers {
            message = message.header(name, value);
        }
        for (name, value) in tags {
            message = message.tag(name, value);
        }
        if workspace_resend {
            message = message.with(workspace_context);
        }

        let provider_message_id = match (workspace_resend, mode) {
            (true, DeliveryMode::Immediate) => mail::mailer("workspace_resend")
                .to(recipient)
                .send(message)
                .await
                .map_err(|error| classify_error(&error))?
                .id()
                .map(str::to_owned),
            (true, DeliveryMode::Queued) => {
                mail::mailer("workspace_resend")
                    .to(recipient)
                    .queue(message)
                    .await
                    .map_err(|error| classify_error(&error))?;
                None
            }
            (false, DeliveryMode::Immediate) => mail::to(recipient)
                .send(message)
                .await
                .map_err(|error| classify_error(&error))?
                .id()
                .map(str::to_owned),
            (false, DeliveryMode::Queued) => {
                mail::to(recipient)
                    .queue(message)
                    .await
                    .map_err(|error| classify_error(&error))?;
                None
            }
        };

        Ok(MailReceipt { provider_message_id })
    }
}

#[cfg(test)]
mod tests {
    use super::{retry_after_seconds, should_block_log_mailer};
    use laravel::config::app::Environment;
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn log_mailer_is_blocked_outside_testing() {
        assert!(should_block_log_mailer(Environment::Local, "log"));
        assert!(should_block_log_mailer(Environment::Production, "log"));
        assert!(!should_block_log_mailer(Environment::Testing, "log"));
        assert!(!should_block_log_mailer(Environment::Local, "smtp"));
    }

    #[test]
    fn retry_after_accepts_seconds_and_http_dates() {
        let now = 1_700_000_000;
        let date = httpdate::fmt_http_date(UNIX_EPOCH + Duration::from_secs((now + 300) as u64));

        assert_eq!(retry_after_seconds("120", now), Some(120));
        assert_eq!(retry_after_seconds(&date, now), Some(300));
        assert_eq!(retry_after_seconds("invalid", now), None);
    }
}
