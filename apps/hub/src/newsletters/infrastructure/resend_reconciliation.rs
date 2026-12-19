use crate::newsletters::ports::{
    BounceKind, DeliveryLookup, DeliveryOutcome, ProviderLookupError, ProviderMessage, ProviderPage, ProviderSummary,
};
use serde::Deserialize;
use std::time::Duration;

pub(super) struct ResendLookup {
    client: reqwest::Client,
    key: String,
    endpoint: reqwest::Url,
}
impl ResendLookup {
    pub fn new(key: &str) -> Result<Self, reqwest::Error> {
        Ok(Self {
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .redirect(reqwest::redirect::Policy::none())
                .build()?,
            key: key.to_owned(),
            endpoint: reqwest::Url::parse("https://api.resend.com/emails").expect("valid Resend URL"),
        })
    }
}
#[derive(Deserialize)]
struct Page {
    data: Vec<Summary>,
    has_more: bool,
}
#[derive(Deserialize)]
struct Summary {
    id: String,
    to: Vec<String>,
}
#[derive(Deserialize)]
struct Email {
    id: String,
    to: Vec<String>,
    last_event: String,
    #[serde(default)]
    tags: Vec<Tag>,
}
#[derive(Deserialize)]
struct Tag {
    name: String,
    value: String,
}
fn outcome(event: &str) -> Option<DeliveryOutcome> {
    match event {
        "sent" => Some(DeliveryOutcome::Accepted),
        "delivered" | "opened" | "clicked" => Some(DeliveryOutcome::Delivered),
        "bounced" => Some(DeliveryOutcome::Bounced(BounceKind::Unknown)),
        "complained" => Some(DeliveryOutcome::Complained),
        _ => None,
    }
}
impl DeliveryLookup for ResendLookup {
    async fn page(&self, after: Option<&str>) -> Result<ProviderPage, ProviderLookupError> {
        let mut request = self
            .client
            .get(self.endpoint.clone())
            .bearer_auth(&self.key)
            .query(&[("limit", "100")]);
        if let Some(after) = after {
            request = request.query(&[("after", after)]);
        }
        let page: Page = request
            .send()
            .await
            .map_err(|_| ProviderLookupError)?
            .error_for_status()
            .map_err(|_| ProviderLookupError)?
            .json()
            .await
            .map_err(|_| ProviderLookupError)?;
        Ok(ProviderPage {
            messages: page
                .data
                .into_iter()
                .map(|s| ProviderSummary {
                    id: s.id,
                    recipients: s.to,
                })
                .collect(),
            has_more: page.has_more,
        })
    }
    async fn retrieve(&self, id: &str) -> Result<ProviderMessage, ProviderLookupError> {
        let mut url = self.endpoint.clone();
        url.path_segments_mut().map_err(|_| ProviderLookupError)?.push(id);
        let email: Email = self
            .client
            .get(url)
            .bearer_auth(&self.key)
            .send()
            .await
            .map_err(|_| ProviderLookupError)?
            .error_for_status()
            .map_err(|_| ProviderLookupError)?
            .json()
            .await
            .map_err(|_| ProviderLookupError)?;
        Ok(ProviderMessage {
            id: email.id,
            recipients: email.to,
            delivery_reference: email
                .tags
                .into_iter()
                .find(|t| t.name == "newsletter_delivery")
                .map(|t| t.value),
            outcome: outcome(&email.last_event),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };

    #[tokio::test]
    async fn adapter_requests_pages_and_parses_email_details() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            for i in 0..2 {
                let (mut socket, _) = listener.accept().unwrap();
                let mut bytes = [0; 4096];
                let n = socket.read(&mut bytes).unwrap();
                let request = String::from_utf8_lossy(&bytes[..n]);
                assert!(request.to_ascii_lowercase().contains("authorization: bearer test-key"));
                let body = if i == 0 {
                    assert!(request.starts_with("GET /emails?limit=100&after=old "));
                    r#"{"data":[{"id":"abc","to":["person@example.test"]}],"has_more":false}"#
                } else {
                    assert!(request.starts_with("GET /emails/abc "));
                    r#"{"id":"abc","to":["person@example.test"],"last_event":"delivered","tags":[{"name":"newsletter_delivery","value":"ref"}]}"#
                };
                write!(socket, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body).unwrap();
            }
        });
        let mut provider = ResendLookup::new("test-key").unwrap();
        provider.endpoint = reqwest::Url::parse(&format!("http://{address}/emails")).unwrap();
        let page = provider.page(Some("old")).await.unwrap();
        assert_eq!(page.messages[0].id, "abc");
        let email = provider.retrieve("abc").await.unwrap();
        assert_eq!(email.delivery_reference.as_deref(), Some("ref"));
        assert_eq!(email.outcome, Some(DeliveryOutcome::Delivered));
        server.join().unwrap();
    }
}
