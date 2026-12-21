use laravel::http::client;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use url::Url;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DomainRecord {
    pub record: String,
    pub name: String,
    #[serde(rename = "type")]
    pub record_type: String,
    pub value: String,
    pub status: String,
    #[serde(default)]
    pub ttl: Option<Value>,
    #[serde(default)]
    pub priority: Option<i64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ResendDomain {
    pub id: String,
    pub name: String,
    pub status: String,
    pub region: String,
    #[serde(default)]
    pub records: Vec<DomainRecord>,
}

#[derive(Deserialize)]
struct MessageResponse {
    id: String,
}

pub(super) struct OutboundEmail<'a> {
    pub from: &'a str,
    pub recipient: &'a str,
    pub subject: &'a str,
    pub text: &'a str,
    pub headers: &'a [(String, String)],
    pub tags: &'a [(String, String)],
    pub idempotency_key: &'a str,
}

pub(crate) struct ResendApiClient {
    api_key: String,
    base_url: Url,
}

impl ResendApiClient {
    pub(crate) fn new(api_key: String, base_url: Option<String>) -> laravel::Result<Self> {
        if api_key.is_empty() {
            return Err(laravel::Error::msg("Resend API key is not configured"));
        }
        let base_url = Url::parse(base_url.as_deref().unwrap_or("https://api.resend.com"))
            .map_err(|error| laravel::Error::msg(error.to_string()))?;
        let local_http =
            base_url.scheme() == "http" && matches!(base_url.host_str(), Some("localhost" | "127.0.0.1" | "::1"));
        if (base_url.scheme() != "https" && !local_http)
            || base_url.host_str().is_none()
            || !base_url.username().is_empty()
            || base_url.password().is_some()
        {
            return Err(laravel::Error::msg("Resend API base URL must use HTTPS"));
        }
        Ok(Self { api_key, base_url })
    }

    fn endpoint(&self, path: &str) -> String {
        format!("{}{}", self.base_url.as_str().trim_end_matches('/'), path)
    }

    pub(crate) async fn create_domain(&self, name: &str, region: &str) -> laravel::Result<ResendDomain> {
        let response = client::post(self.endpoint("/domains"))
            .token(&self.api_key)
            .json(json!({
                "name": name,
                "region": region,
                "capabilities": {"sending": "enabled", "receiving": "disabled"},
            }))
            .ensure_successful()
            .await?;
        Ok(response.json::<ResendDomain>()?)
    }

    pub(crate) async fn get_domain(&self, id: &str) -> laravel::Result<ResendDomain> {
        let response = client::get(self.endpoint(&format!("/domains/{id}")))
            .token(&self.api_key)
            .ensure_successful()
            .await?;
        Ok(response.json::<ResendDomain>()?)
    }

    pub(crate) async fn verify_domain(&self, id: &str) -> laravel::Result<ResendDomain> {
        client::post(self.endpoint(&format!("/domains/{id}/verify")))
            .token(&self.api_key)
            .ensure_successful()
            .await?;
        self.get_domain(id).await
    }

    pub(crate) async fn delete_domain(&self, id: &str) -> laravel::Result<()> {
        client::delete(self.endpoint(&format!("/domains/{id}")))
            .token(&self.api_key)
            .ensure_successful()
            .await?;
        Ok(())
    }

    pub(super) async fn send_email(&self, email: OutboundEmail<'_>) -> laravel::Result<String> {
        let headers = email
            .headers
            .iter()
            .map(|(name, value)| (name.clone(), Value::String(value.clone())))
            .collect::<serde_json::Map<String, Value>>();
        let tags = email
            .tags
            .iter()
            .map(|(name, value)| json!({"name":name,"value":value}))
            .collect::<Vec<_>>();
        let message = client::post(self.endpoint("/emails"))
            .token(&self.api_key)
            .header("Idempotency-Key", email.idempotency_key)
            .json(json!({
                "from": email.from,
                "to": [email.recipient],
                "subject": email.subject,
                "text": email.text,
                "headers": headers,
                "tags": tags,
            }))
            .ensure_successful()
            .await?
            .json::<MessageResponse>()?;
        Ok(message.id)
    }
}
