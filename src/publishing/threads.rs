use super::{application::Author, domain::Outcome, now};
use crate::config::services::Threads;
use reqwest::Client;
use serde_json::Value;

const GRAPH: &str = "https://graph.threads.net";

pub(super) fn authorize(state: &str) -> laravel::Result<String> {
    let config = laravel::config();
    let settings = config.section::<Threads>();
    let uri = url::Url::parse_with_params(
        "https://www.threads.com/oauth/authorize",
        [
            ("response_type", "code"),
            ("client_id", settings.client_id.as_deref().unwrap_or_default()),
            ("redirect_uri", settings.redirect.as_deref().unwrap_or_default()),
            ("state", state),
            ("scope", "threads_basic,threads_content_publish"),
        ],
    )
    .map_err(|_| laravel::abort(503))?;
    Ok(uri.to_string())
}

pub(super) async fn exchange(http: Client, code: &str) -> Option<(String, String, i64)> {
    let config = laravel::config();
    let settings = config.section::<Threads>();
    let token = http
        .post(format!("{GRAPH}/oauth/access_token"))
        .form(&[
            ("client_id", settings.client_id.as_deref()?),
            ("client_secret", settings.secret.as_deref()?),
            ("code", code),
            ("grant_type", "authorization_code"),
            ("redirect_uri", settings.redirect.as_deref()?),
        ])
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json::<Value>()
        .await
        .ok()?;
    let id = token.get("user_id")?;
    let subject = if let Some(value) = id.as_str() {
        value.to_owned()
    } else {
        id.as_u64()?.to_string()
    };
    let long = http
        .get(format!("{GRAPH}/access_token"))
        .query(&[
            ("grant_type", "th_exchange_token"),
            ("client_secret", settings.secret.as_deref()?),
            ("access_token", token.get("access_token")?.as_str()?),
        ])
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json::<Value>()
        .await
        .ok()?;
    Some((
        subject,
        long["access_token"].as_str()?.into(),
        now().checked_add(long["expires_in"].as_i64()?)?,
    ))
}

async fn container(http: &Client, token: &str, body: &str, url: Option<&str>) -> Result<String, Outcome> {
    let mut fields = vec![("text", body)];
    if let Some(image) = url {
        fields.extend([("media_type", "IMAGE"), ("image_url", image)]);
    } else {
        fields.push(("media_type", "TEXT"));
    }
    let failure = || Outcome::Failed("container");
    let response = http
        .post(format!("{GRAPH}/v1.0/me/threads"))
        .bearer_auth(token)
        .form(&fields)
        .send()
        .await
        .map_err(|_| failure())?;
    match response.status().as_u16() {
        429 => return Err(Outcome::Throttled),
        401 | 403 => return Err(Outcome::Failed("reconnect")),
        200..=299 => {}
        _ => return Err(failure()),
    }
    let result = response.json::<Value>().await.map_err(|_| failure())?;
    let id = result["id"]
        .as_str()
        .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
        .ok_or_else(failure)?;
    for _ in 0..8 {
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        let status = http
            .get(format!("{GRAPH}/v1.0/{id}?fields=status"))
            .bearer_auth(token)
            .send()
            .await
            .map_err(|_| failure())?
            .json::<Value>()
            .await
            .map_err(|_| failure())?;
        match status["status"].as_str() {
            Some("FINISHED") => return Ok(id.to_owned()),
            Some("IN_PROGRESS") => continue,
            _ => return Err(failure()),
        }
    }
    Err(failure())
}

pub(super) async fn publish(http: &Client, token: &str, body: &str, author: Author, file: Option<u64>) -> Outcome {
    let url = if let Some(file) = file {
        let base = laravel::config().app.url.trim_end_matches('/').to_owned();
        if !base.starts_with("https://") {
            return Outcome::Failed("https_required");
        }
        let Ok(grant) = crate::media::grant(author, file) else {
            return Outcome::Failed("image");
        };
        Some(format!("{base}/delivery/images/{grant}"))
    } else {
        None
    };
    let id = match container(http, token, body, url.as_deref()).await {
        Ok(id) => id,
        Err(outcome) => return outcome,
    };
    let Ok(response) = http
        .post(format!("{GRAPH}/v1.0/me/threads_publish"))
        .bearer_auth(token)
        .form(&[("creation_id", id)])
        .send()
        .await
    else {
        return Outcome::Uncertain;
    };
    match response.status().as_u16() {
        200..=299 => response
            .json::<Value>()
            .await
            .ok()
            .and_then(|v| {
                v["id"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .map(|s| Outcome::Accepted(s.into()))
            })
            .unwrap_or(Outcome::Uncertain),
        401 | 403 => Outcome::Failed("reconnect"),
        429 => Outcome::Throttled,
        400 | 422 => Outcome::Failed("rejected"),
        _ => Outcome::Uncertain,
    }
}
