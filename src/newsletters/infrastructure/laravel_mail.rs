use laravel::mail::{self, Message};

use crate::newsletters::ports::{DeliveryMode, MailError, MailReceipt, Mailer, OutboundMessage};

pub(crate) struct LaravelMailer;

fn classify_error(error: &laravel::Error) -> MailError {
    let rejected = error.chain().any(|source| {
        source
            .downcast_ref::<laravel::http::client::Error>()
            .and_then(|error| error.response())
            .is_some_and(|response| {
                let status = response.status();
                status.is_client_error() && !matches!(status.as_u16(), 408 | 409)
            })
    });
    if rejected {
        MailError::Rejected
    } else {
        MailError::Ambiguous
    }
}

impl Mailer for LaravelMailer {
    async fn deliver(&self, outbound: OutboundMessage, mode: DeliveryMode) -> Result<MailReceipt, MailError> {
        let recipient = outbound.recipient;
        let mut message = Message::new().subject(outbound.subject).text(outbound.text);
        for (name, value) in outbound.headers {
            message = message.header(name, value);
        }
        for (name, value) in outbound.tags {
            message = message.tag(name, value);
        }

        let provider_message_id = match mode {
            DeliveryMode::Immediate => mail::to(recipient)
                .send(message)
                .await
                .map_err(|error| classify_error(&error))?
                .id()
                .map(str::to_owned),
            DeliveryMode::Queued => {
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
