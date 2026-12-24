use super::{accounts::Profile, application::Author, domain::Outcome, infrastructure, now};
use crate::config::services::Threads;
use reqwest::Client;
use serde_json::Value;
use url::Url;

pub(super) fn authorize(state: &str, target: &str, client_id: &str, redirect: &str) -> laravel::Result<String> {
    let config = laravel::config();
    let settings = config.section::<Threads>();
    let base = infrastructure::threads_authorization_base(settings.authorization_base_url.as_deref());
    authorization_url(&base, client_id, redirect, state)
        .filter(|_| target == "live" || target == "wiremock")
        .ok_or_else(|| laravel::abort(503))
}

pub(super) fn authorization_url(base: &str, client_id: &str, redirect: &str, state: &str) -> Option<String> {
    let endpoint = infrastructure::provider_endpoint(base, "oauth/authorize", &["threads.com", "www.threads.com"])?;
    Url::parse_with_params(
        endpoint.as_str(),
        [
            ("response_type", "code"),
            ("client_id", client_id),
            ("redirect_uri", redirect),
            ("state", state),
            ("scope", "threads_basic,threads_content_publish"),
        ],
    )
    .ok()
    .map(|url| url.to_string())
}

pub(super) async fn exchange(
    http: Client,
    code: &str,
    client_id: &str,
    secret: &str,
    redirect: &str,
) -> Option<Profile> {
    let config = laravel::config();
    let settings = config.section::<Threads>();
    let base = infrastructure::threads_api_base(settings.api_base_url.as_deref())?;
    let (subject, token, expires_in) = exchange_with_base(&http, code, &base, client_id, secret, redirect).await?;
    // Threads reports no profile or scopes in this exchange.
    Some(Profile::bare(subject, token, now().checked_add(expires_in)?))
}

pub(super) async fn exchange_with_base(
    http: &Client,
    code: &str,
    base: &str,
    client_id: &str,
    secret: &str,
    redirect: &str,
) -> Option<(String, String, i64)> {
    let token_url = infrastructure::provider_endpoint(base, "oauth/access_token", &["graph.threads.net"])?;
    let long_token_url = infrastructure::provider_endpoint(base, "access_token", &["graph.threads.net"])?;
    let token = http
        .post(token_url)
        .form(&[
            ("client_id", client_id),
            ("client_secret", secret),
            ("code", code),
            ("grant_type", "authorization_code"),
            ("redirect_uri", redirect),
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
        .get(long_token_url)
        .query(&[
            ("grant_type", "th_exchange_token"),
            ("client_secret", secret),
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
        long["expires_in"].as_i64()?,
    ))
}

pub(super) fn is_path_id(value: &str, base: &str) -> bool {
    let safe = !value.is_empty()
        && value.len() <= 128
        && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
    safe && (value.bytes().all(|byte| byte.is_ascii_digit()) || infrastructure::is_local_wiremock_base(base))
}

fn api_endpoint(base: &str, path: &str) -> Option<Url> {
    infrastructure::provider_endpoint(base, path, &["graph.threads.net"])
}

async fn container(
    http: &Client,
    base: &str,
    token: &str,
    user_id: &str,
    body: &str,
    image: Option<&str>,
) -> Result<String, Outcome> {
    if !is_path_id(user_id, base) {
        return Err(Outcome::Failed("container"));
    }
    let path = format!("v1.0/{user_id}/threads");
    let url = api_endpoint(base, &path).ok_or(Outcome::Failed("disabled"))?;
    let mut fields = vec![("access_token", token), ("text", body), ("media_type", "TEXT")];
    if let Some(image) = image {
        fields[2].1 = "IMAGE";
        fields.push(("image_url", image));
    }
    let failure = || Outcome::Failed("container");
    let response = http
        .post(url)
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
        .filter(|id| is_path_id(id, base))
        .ok_or_else(failure)?;
    for _ in 0..8 {
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        let path = format!("v1.0/{id}");
        let mut status_url = api_endpoint(base, &path).ok_or(Outcome::Failed("disabled"))?;
        status_url
            .query_pairs_mut()
            .append_pair("fields", "status")
            .append_pair("access_token", token);
        let response = http
            .get(status_url)
            .bearer_auth(token)
            .send()
            .await
            .map_err(|_| failure())?;
        match response.status().as_u16() {
            429 => return Err(Outcome::Throttled),
            401 | 403 => return Err(Outcome::Failed("reconnect")),
            200..=299 => {}
            _ => return Err(failure()),
        }
        let status = response.json::<Value>().await.map_err(|_| failure())?;
        match status["status"].as_str() {
            Some("FINISHED") => return Ok(id.to_owned()),
            Some("IN_PROGRESS") => continue,
            _ => return Err(failure()),
        }
    }
    Err(failure())
}

pub(super) async fn publish(
    http: &Client,
    token: &str,
    user_id: &str,
    body: &str,
    author: Author,
    file: Option<uuid::Uuid>,
    recheck: impl AsyncFnOnce() -> Result<(), &'static str>,
) -> Outcome {
    let config = laravel::config();
    let settings = config.section::<Threads>();
    let Some(base) = infrastructure::threads_api_base(settings.api_base_url.as_deref()) else {
        return Outcome::Failed("disabled");
    };
    publish_with_base(http, &base, token, user_id, body, author, file, recheck).await
}

#[allow(clippy::too_many_arguments)]
pub(super) async fn publish_with_base(
    http: &Client,
    base: &str,
    token: &str,
    user_id: &str,
    body: &str,
    author: Author,
    file: Option<uuid::Uuid>,
    recheck: impl AsyncFnOnce() -> Result<(), &'static str>,
) -> Outcome {
    let image = if let Some(file) = file {
        let app_url = laravel::config().app.url.trim_end_matches('/').to_owned();
        if !app_url.starts_with("https://") {
            return Outcome::Failed("https_required");
        }
        let Ok(grant) = crate::media::grant(author, file) else {
            return Outcome::Failed("image");
        };
        Some(format!("{app_url}/delivery/images/{grant}"))
    } else {
        None
    };
    let id = match container(http, base, token, user_id, body, image.as_deref()).await {
        Ok(id) => id,
        Err(outcome) => return outcome,
    };
    if let Err(code) = recheck().await {
        return Outcome::Failed(code);
    }
    let path = format!("v1.0/{user_id}/threads_publish");
    let Some(url) = api_endpoint(base, &path) else {
        return Outcome::Failed("disabled");
    };
    let Ok(response) = http
        .post(url)
        .bearer_auth(token)
        .form(&[("access_token", token), ("creation_id", id.as_str())])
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
