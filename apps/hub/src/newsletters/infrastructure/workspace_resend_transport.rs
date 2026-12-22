use laravel::mail::{Email, SentMessage, Transport, TransportOption};
use serde::{Deserialize, Serialize};

use crate::newsletters::{
    infrastructure::resend_api::{OutboundEmail, ResendApiClient},
    providers,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct WorkspaceSendContext {
    pub workspace_id: uuid::Uuid,
    pub idempotency_key: String,
    pub headers: Vec<(String, String)>,
    pub tags: Vec<(String, String)>,
}

impl TransportOption for WorkspaceSendContext {
    const NAME: &'static str = "newsletters.workspace-send";
}

#[derive(Clone)]
pub(crate) struct WorkspaceResendTransport {
    api_base_url: Option<String>,
}

impl WorkspaceResendTransport {
    pub(crate) fn new(api_base_url: Option<String>) -> Self {
        Self { api_base_url }
    }
}

impl Transport for WorkspaceResendTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let context = email
            .option::<WorkspaceSendContext>()?
            .ok_or_else(|| laravel::abort(500))?;
        let api_key = providers::resend_key(context.workspace_id)
            .await?
            .ok_or_else(|| laravel::abort(409))?;
        let recipient = email
            .to()
            .first()
            .map(ToString::to_string)
            .ok_or_else(|| laravel::abort(422))?;
        let from = email.from().to_string();
        let text = email.text().ok_or_else(|| laravel::abort(422))?;
        let client = ResendApiClient::new(api_key, self.api_base_url.clone())?;
        let id = client
            .send_email(OutboundEmail {
                from: &from,
                recipient: &recipient,
                subject: email.subject(),
                text,
                headers: &context.headers,
                tags: &context.tags,
                idempotency_key: &context.idempotency_key,
            })
            .await?;
        Ok(SentMessage::new(id))
    }
}
