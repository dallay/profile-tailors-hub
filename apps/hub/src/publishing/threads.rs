use super::{
    accounts::Profile,
    application::Author,
    domain::Outcome,
    infrastructure::{self, ProfileLookup},
    now,
};
use crate::config::services::Threads;
use reqwest::Client;
use serde_json::Value;
use std::time::Duration;
use tokio::task::JoinSet;
use url::Url;

const MAX_CONCURRENCY: usize = 5;
const POLL_ROUNDS: usize = 8;
const POLL_INTERVAL: Duration = Duration::from_secs(2);
pub(super) const OAUTH_SCOPES: &str = "threads_basic,threads_content_publish,threads_manage_replies";
pub(super) const MANAGE_REPLIES_SCOPE: &str = "threads_manage_replies";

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
            ("scope", OAUTH_SCOPES),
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
    let mut profile = Profile::bare(subject, token, now().checked_add(expires_in)?);
    profile.scopes = Some(OAUTH_SCOPES.to_owned());
    if let Some((name, avatar)) = profile_details(&http, &base, &profile.token).await {
        profile.display_name = name;
        profile.avatar_url = avatar;
    }
    Some(profile)
}

/// The member's name and picture. The token exchange reports neither, and a connection
/// still succeeds when this lookup fails.
pub(super) async fn profile_details(
    http: &Client,
    base: &str,
    token: &str,
) -> Option<(Option<String>, Option<String>)> {
    match lookup_profile(http, base, token).await {
        ProfileLookup::Found { name, picture } => Some((name, picture)),
        ProfileLookup::Rejected | ProfileLookup::Unavailable => None,
    }
}

/// The current name and picture of a connected profile, on the configured Threads API.
pub(super) async fn current_profile(http: &Client, token: &str) -> ProfileLookup {
    let config = laravel::config();
    let settings = config.section::<Threads>();
    match infrastructure::threads_api_base(settings.api_base_url.as_deref()) {
        Some(base) => lookup_profile(http, &base, token).await,
        None => ProfileLookup::Unavailable,
    }
}

/// Meta answers an expired or revoked token with OAuth error 190.
const INVALID_TOKEN: i64 = 190;

pub(super) async fn lookup_profile(http: &Client, base: &str, token: &str) -> ProfileLookup {
    let Some(mut url) = api_endpoint(base, "v1.0/me") else {
        return ProfileLookup::Unavailable;
    };
    url.query_pairs_mut()
        .append_pair("fields", "id,username,name,threads_profile_picture_url")
        .append_pair("access_token", token);
    let Ok(response) = http.get(url).send().await else {
        return ProfileLookup::Unavailable;
    };
    let status = response.status();
    let Ok(profile) = response.json::<Value>().await else {
        return ProfileLookup::Unavailable;
    };
    if !status.is_success() {
        let rejected =
            status == reqwest::StatusCode::UNAUTHORIZED || profile["error"]["code"].as_i64() == Some(INVALID_TOKEN);
        return if rejected {
            ProfileLookup::Rejected
        } else {
            ProfileLookup::Unavailable
        };
    }
    let text = |key: &str| {
        profile[key]
            .as_str()
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    };
    ProfileLookup::Found {
        name: text("name").or_else(|| text("username")),
        picture: infrastructure::profile_picture(text("threads_profile_picture_url"), base),
    }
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

/// Creates a media container with `fields` and returns its validated container id.
async fn create_container(
    http: &Client,
    base: &str,
    token: &str,
    user_id: &str,
    fields: &[(&str, &str)],
) -> Result<String, Outcome> {
    if !is_path_id(user_id, base) {
        return Err(Outcome::Failed("container"));
    }
    let path = format!("v1.0/{user_id}/threads");
    let url = api_endpoint(base, &path).ok_or(Outcome::Failed("disabled"))?;
    let mut fields = fields.to_vec();
    fields.push(("access_token", token));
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
    result["id"]
        .as_str()
        .filter(|id| is_path_id(id, base))
        .map(str::to_owned)
        .ok_or_else(failure)
}

/// Checks a single container's processing status, returning `Ok(true)` when `FINISHED`
/// and `Ok(false)` while `IN_PROGRESS`.
async fn poll_container_status(http: &Client, base: &str, token: &str, id: &str) -> Result<bool, Outcome> {
    let failure = || Outcome::Failed("container");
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
        Some("FINISHED") => Ok(true),
        Some("IN_PROGRESS") => Ok(false),
        _ => Err(failure()),
    }
}

/// Waits for all `ids` to reach `FINISHED` in shared polling rounds with bounded concurrency,
/// skipping IDs that already finished, running `recheck` before each bounded polling batch,
/// and aborting in-flight polls on the first error.
async fn wait_for_containers(
    http: &Client,
    base: &str,
    token: &str,
    ids: &[String],
    recheck: &impl AsyncFn() -> Result<(), &'static str>,
) -> Result<(), Outcome> {
    let mut pending = ids.to_vec();
    if pending.is_empty() {
        return Ok(());
    }
    for _ in 0..POLL_ROUNDS {
        tokio::time::sleep(POLL_INTERVAL).await;
        let mut next_pending = Vec::new();
        for batch in pending.chunks(MAX_CONCURRENCY) {
            recheck().await.map_err(Outcome::Failed)?;
            let mut in_flight = JoinSet::new();
            for id in batch {
                let http = http.clone();
                let base = base.to_owned();
                let token = token.to_owned();
                let id = id.clone();
                in_flight.spawn(async move {
                    let finished = poll_container_status(&http, &base, &token, &id).await?;
                    Ok::<(String, bool), Outcome>((id, finished))
                });
            }
            while let Some(joined) = in_flight.join_next().await {
                match joined {
                    Ok(Ok((_, true))) => {}
                    Ok(Ok((id, false))) => next_pending.push(id),
                    Ok(Err(outcome)) => {
                        in_flight.abort_all();
                        return Err(outcome);
                    }
                    Err(_) => {
                        in_flight.abort_all();
                        return Err(Outcome::Failed("container"));
                    }
                }
            }
        }
        pending = next_pending;
        if pending.is_empty() {
            return Ok(());
        }
    }
    Err(Outcome::Failed("container"))
}

/// Creates a media container with `fields` and waits until Threads has processed it.
async fn container(
    http: &Client,
    base: &str,
    token: &str,
    user_id: &str,
    fields: &[(&str, &str)],
) -> Result<String, Outcome> {
    let id = create_container(http, base, token, user_id, fields).await?;
    for _ in 0..POLL_ROUNDS {
        tokio::time::sleep(POLL_INTERVAL).await;
        if poll_container_status(http, base, token, &id).await? {
            return Ok(id);
        }
    }
    Err(Outcome::Failed("container"))
}

/// A carousel: one item container per image created and polled in bounded batches with access
/// rechecks before each provider work batch, then the carousel that holds them and the text.
#[allow(clippy::too_many_arguments)]
pub(super) async fn carousel(
    http: &Client,
    base: &str,
    token: &str,
    user_id: &str,
    body: &str,
    images: &[String],
    reply_to_id: Option<&str>,
    recheck: &impl AsyncFn() -> Result<(), &'static str>,
) -> Result<String, Outcome> {
    let mut children: Vec<String> = Vec::with_capacity(images.len());
    for batch in images.chunks(MAX_CONCURRENCY) {
        recheck().await.map_err(Outcome::Failed)?;
        let mut batch_ids: Vec<Option<String>> = vec![None; batch.len()];
        let mut in_flight = JoinSet::new();
        for (index, image) in batch.iter().enumerate() {
            let http = http.clone();
            let base = base.to_owned();
            let token = token.to_owned();
            let user_id = user_id.to_owned();
            let image = image.clone();
            in_flight.spawn(async move {
                let item = [
                    ("media_type", "IMAGE"),
                    ("is_carousel_item", "true"),
                    ("image_url", image.as_str()),
                ];
                let id = create_container(&http, &base, &token, &user_id, &item).await?;
                Ok::<(usize, String), Outcome>((index, id))
            });
        }
        while let Some(joined) = in_flight.join_next().await {
            match joined {
                Ok(Ok((index, id))) => batch_ids[index] = Some(id),
                Ok(Err(outcome)) => {
                    in_flight.abort_all();
                    return Err(outcome);
                }
                Err(_) => {
                    in_flight.abort_all();
                    return Err(Outcome::Failed("container"));
                }
            }
        }
        for id in batch_ids {
            children.push(id.ok_or(Outcome::Failed("container"))?);
        }
    }
    wait_for_containers(http, base, token, &children, recheck).await?;
    recheck().await.map_err(Outcome::Failed)?;
    let children = children.join(",");
    let mut fields = vec![
        ("media_type", "CAROUSEL"),
        ("children", children.as_str()),
        ("text", body),
    ];
    if let Some(parent_id) = reply_to_id {
        fields.push(("reply_to_id", parent_id));
    }
    let parent = create_container(http, base, token, user_id, &fields).await?;
    wait_for_containers(http, base, token, std::slice::from_ref(&parent), recheck).await?;
    Ok(parent)
}

#[allow(clippy::too_many_arguments)]
pub(super) async fn publish(
    http: &Client,
    token: &str,
    user_id: &str,
    body: &str,
    author: Author,
    files: &[uuid::Uuid],
    reply_to_id: Option<&str>,
    recheck: impl AsyncFn() -> Result<(), &'static str>,
) -> Outcome {
    let config = laravel::config();
    let settings = config.section::<Threads>();
    let Some(base) = infrastructure::threads_api_base(settings.api_base_url.as_deref()) else {
        return Outcome::Failed("disabled");
    };
    publish_with_base(http, &base, token, user_id, body, author, files, reply_to_id, recheck).await
}

#[allow(clippy::too_many_arguments)]
pub(super) async fn publish_with_base(
    http: &Client,
    base: &str,
    token: &str,
    user_id: &str,
    body: &str,
    author: Author,
    files: &[uuid::Uuid],
    reply_to_id: Option<&str>,
    recheck: impl AsyncFn() -> Result<(), &'static str>,
) -> Outcome {
    if let Some(parent_id) = reply_to_id
        && !is_path_id(parent_id, base)
    {
        return Outcome::Failed("container");
    }
    let mut images = Vec::with_capacity(files.len());
    if !files.is_empty() {
        let app_url = laravel::config().app.url.trim_end_matches('/').to_owned();
        if !app_url.starts_with("https://") {
            return Outcome::Failed("https_required");
        }
        for file in files {
            let Ok(grant) = crate::media::grant(author, *file) else {
                return Outcome::Failed("image");
            };
            images.push(format!("{app_url}/delivery/images/{grant}"));
        }
    }
    let created = match images.as_slice() {
        [] => {
            let mut fields = vec![("media_type", "TEXT"), ("text", body)];
            if let Some(parent_id) = reply_to_id {
                fields.push(("reply_to_id", parent_id));
            }
            container(http, base, token, user_id, &fields).await
        }
        [image] => {
            let mut fields = vec![("media_type", "IMAGE"), ("text", body), ("image_url", image.as_str())];
            if let Some(parent_id) = reply_to_id {
                fields.push(("reply_to_id", parent_id));
            }
            container(http, base, token, user_id, &fields).await
        }
        images => carousel(http, base, token, user_id, body, images, reply_to_id, &recheck).await,
    };
    let id = match created {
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
