use super::{accounts::Profile, domain::Outcome, now};
use crate::config::services::Publishing;
use laravel::config::app::Environment;
use reqwest::{Client, redirect::Policy};
use serde::Deserialize;
use serde_json::json;
use tokio::task::JoinSet;
use url::Url;

const MAX_CONCURRENCY: usize = 5;

const LINKEDIN_API: &str = "https://api.linkedin.com";
const LINKEDIN_OAUTH: &str = "https://www.linkedin.com";
const LINKEDIN_VERSION: &str = "202611";
const THREADS_API: &str = "https://graph.threads.net";
const THREADS_OAUTH: &str = "https://threads.com";

fn is_local_host(host: &str) -> bool {
    matches!(
        host,
        "localhost" | "127.0.0.1" | "[::1]" | "wiremock" | "social-api-wiremock"
    )
}

fn configured_base(value: &str, allowed_hosts: &[&str]) -> Option<Url> {
    let url = Url::parse(value).ok()?;
    let host = url.host_str()?;
    let secure_provider = url.scheme() == "https" && allowed_hosts.contains(&host);
    let local_wiremock = url.scheme() == "http" && is_local_host(host);
    if (!secure_provider && !local_wiremock)
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || !matches!(url.path(), "" | "/")
    {
        return None;
    }
    Some(url)
}

pub(super) fn provider_endpoint(base: &str, path: &str, allowed_hosts: &[&str]) -> Option<Url> {
    configured_base(base, allowed_hosts)?
        .join(path.trim_start_matches('/'))
        .ok()
}

pub(super) fn is_local_wiremock_base(base: &str) -> bool {
    configured_base(base, &[]).is_some_and(|url| is_local_host(url.host_str().unwrap_or_default()))
}

/// A member's picture as the browser may load it: a provider's `https://` URL, or an inline image
/// from local WireMock, whose own `http://` address the browser could not reach from a container.
pub(super) fn profile_picture(picture: Option<String>, base: &str) -> Option<String> {
    picture.filter(|picture| {
        picture.starts_with("https://") || (picture.starts_with("data:image/") && is_local_wiremock_base(base))
    })
}

fn provider_base(value: Option<&str>, default: &str, allowed_hosts: &[&str]) -> Option<String> {
    let value = value.filter(|value| !value.trim().is_empty()).unwrap_or(default);
    let url = configured_base(value, allowed_hosts)?;
    Some(url.origin().ascii_serialization())
}

pub(crate) fn delivery_target_for_bases(bases: &[&str]) -> Option<&'static str> {
    let local = is_local_wiremock_base(bases.first()?);
    if bases.iter().all(|base| is_local_wiremock_base(base) == local) {
        Some(if local { "wiremock" } else { "live" })
    } else {
        None
    }
}

fn provider_target(threads: bool) -> Option<&'static str> {
    let config = laravel::config();
    if threads {
        let settings = config.section::<crate::config::services::Threads>();
        let api = threads_api_base(settings.api_base_url.as_deref())?;
        let authorization = provider_base(
            settings.authorization_base_url.as_deref(),
            THREADS_OAUTH,
            &["threads.com", "www.threads.com"],
        )?;
        delivery_target_for_bases(&[&api, &authorization])
    } else {
        let settings = config.section::<Publishing>();
        let api = linkedin_api_base(settings.api_base_url.as_deref())?;
        let token = linkedin_token_base(settings.token_base_url.as_deref())?;
        let authorization = provider_base(
            settings.authorization_base_url.as_deref(),
            LINKEDIN_OAUTH,
            &["www.linkedin.com"],
        )?;
        delivery_target_for_bases(&[&api, &token, &authorization])
    }
}

pub(crate) fn oauth_credentials_for_target<'a>(
    target: &str,
    live_client_id: Option<&'a str>,
    live_secret: Option<&'a str>,
    wiremock_client_id: Option<&'a str>,
    wiremock_secret: Option<&'a str>,
) -> Option<(&'a str, &'a str)> {
    let (client_id, secret) = match target {
        "live" => (live_client_id, live_secret),
        "wiremock" => (wiremock_client_id, wiremock_secret),
        _ => return None,
    };
    Some((
        client_id.filter(|value| !value.trim().is_empty())?,
        secret.filter(|value| !value.trim().is_empty())?,
    ))
}

pub(crate) fn oauth_credentials(threads: bool, target: &str) -> Option<(String, String, String)> {
    let config = laravel::config();
    if threads {
        let settings = config.section::<crate::config::services::Threads>();
        let (client_id, secret) = oauth_credentials_for_target(
            target,
            settings.client_id.as_deref(),
            settings.secret.as_deref(),
            settings.wiremock_client_id.as_deref(),
            settings.wiremock_secret.as_deref(),
        )?;
        let redirect = settings.redirect.as_deref().filter(|value| !value.trim().is_empty())?;
        Some((client_id.to_owned(), secret.to_owned(), redirect.to_owned()))
    } else {
        let settings = config.section::<Publishing>();
        let (client_id, secret) = oauth_credentials_for_target(
            target,
            settings.client_id.as_deref(),
            settings.secret.as_deref(),
            settings.wiremock_client_id.as_deref(),
            settings.wiremock_secret.as_deref(),
        )?;
        let redirect = settings.redirect.as_deref().filter(|value| !value.trim().is_empty())?;
        Some((client_id.to_owned(), secret.to_owned(), redirect.to_owned()))
    }
}

pub(crate) fn delivery_target(threads: bool) -> Option<&'static str> {
    match driver(threads) {
        "simulated" => Some("simulated"),
        "linkedin" | "threads" => provider_target(threads),
        _ => None,
    }
}

fn linkedin_api_base(value: Option<&str>) -> Option<String> {
    provider_base(value, LINKEDIN_API, &["api.linkedin.com"])
}

fn linkedin_token_base(value: Option<&str>) -> Option<String> {
    provider_base(value, LINKEDIN_OAUTH, &["www.linkedin.com"])
}

pub(crate) fn linkedin_authorization_base(value: Option<&str>) -> String {
    provider_base(value, LINKEDIN_OAUTH, &["www.linkedin.com"]).unwrap_or_else(|| LINKEDIN_OAUTH.to_owned())
}

pub(super) fn threads_api_base(value: Option<&str>) -> Option<String> {
    provider_base(value, THREADS_API, &["graph.threads.net"])
}

pub(crate) fn threads_authorization_base(value: Option<&str>) -> String {
    provider_base(value, THREADS_OAUTH, &["threads.com", "www.threads.com"]).unwrap_or_else(|| THREADS_OAUTH.to_owned())
}

fn linkedin_version(value: Option<&str>) -> &str {
    value.filter(|value| !value.is_empty()).unwrap_or(LINKEDIN_VERSION)
}

pub(crate) fn driver(threads: bool) -> &'static str {
    let config = laravel::config();
    let configured = if threads {
        config.section::<crate::config::services::Threads>().driver.clone()
    } else {
        config.section::<Publishing>().driver.clone()
    };
    if configured.as_deref() == Some("simulated") && matches!(config.app.env, Environment::Local | Environment::Testing)
    {
        return "simulated";
    }

    let expected = if threads { "threads" } else { "linkedin" };
    if configured.as_deref() != Some(expected) {
        return "disabled";
    }
    let Some(target) = provider_target(threads) else {
        return "disabled";
    };
    if oauth_credentials(threads, target).is_some() {
        expected
    } else {
        "disabled"
    }
}

fn client() -> Result<Client, reqwest::Error> {
    Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .redirect(Policy::none())
        .build()
}

pub(crate) fn authorize(state: &str, threads: bool) -> laravel::Result<String> {
    let target = delivery_target(threads).ok_or_else(|| laravel::abort(503))?;
    let (client_id, _, redirect) = oauth_credentials(threads, target).ok_or_else(|| laravel::abort(503))?;
    let config = laravel::config();
    if threads {
        return super::threads::authorize(state, target, &client_id, &redirect);
    }
    let settings = config.section::<Publishing>();
    let base = linkedin_authorization_base(settings.authorization_base_url.as_deref());
    linkedin_authorization_url(&base, &client_id, &redirect, state).ok_or_else(|| laravel::abort(503))
}

#[derive(Deserialize)]
struct Token {
    access_token: String,
    expires_in: i64,
    /// The scopes LinkedIn granted, when it says.
    scope: Option<String>,
}
#[derive(Deserialize)]
struct UserInfo {
    sub: String,
    name: Option<String>,
    picture: Option<String>,
}

pub(super) fn linkedin_authorization_url(base: &str, client_id: &str, redirect: &str, state: &str) -> Option<String> {
    let endpoint = provider_endpoint(base, "oauth/v2/authorization", &["www.linkedin.com"])?;
    url::Url::parse_with_params(
        endpoint.as_str(),
        [
            ("response_type", "code"),
            ("client_id", client_id),
            ("redirect_uri", redirect),
            ("state", state),
            ("scope", "openid profile w_member_social"),
        ],
    )
    .ok()
    .map(|url| url.to_string())
}

#[allow(clippy::too_many_arguments)]
pub(super) async fn linkedin_exchange(
    http: &Client,
    code: &str,
    token_base: &str,
    api_base: &str,
    client_id: &str,
    secret: &str,
    redirect: &str,
    at: i64,
) -> Option<Profile> {
    let token_url = provider_endpoint(token_base, "oauth/v2/accessToken", &["www.linkedin.com"])?;
    let profile_url = provider_endpoint(api_base, "v2/userinfo", &["api.linkedin.com"])?;
    let token = http
        .post(token_url)
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", code),
            ("client_id", client_id),
            ("client_secret", secret),
            ("redirect_uri", redirect),
        ])
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json::<Token>()
        .await
        .ok()?;
    let profile = http
        .get(profile_url)
        .bearer_auth(&token.access_token)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json::<UserInfo>()
        .await
        .ok()?;
    Some(Profile {
        subject: profile.sub,
        expires_at: at.checked_add(token.expires_in)?,
        token: token.access_token,
        display_name: profile.name.filter(|name| !name.is_empty()),
        avatar_url: profile_picture(profile.picture, api_base),
        scopes: token.scope.filter(|scope| !scope.is_empty()),
    })
}

/// What a provider says about a connected profile when it is asked again.
pub(crate) enum ProfileLookup {
    Found {
        name: Option<String>,
        picture: Option<String>,
    },
    /// The provider no longer accepts the credential: the account needs a reconnect.
    Rejected,
    /// The lookup did not finish, or the provider is not set up here; ask another time.
    Unavailable,
}

/// Asks the provider for the current name and picture of a profile, with its stored credential.
pub(crate) async fn current_profile(threads: bool, credential: &str) -> ProfileLookup {
    let Ok(token) = laravel::crypt::decrypt_string(credential) else {
        return ProfileLookup::Rejected;
    };
    let Ok(http) = client() else {
        return ProfileLookup::Unavailable;
    };
    if threads {
        return super::threads::current_profile(&http, &token).await;
    }
    let config = laravel::config();
    let settings = config.section::<Publishing>();
    let Some(api_base) = linkedin_api_base(settings.api_base_url.as_deref()) else {
        return ProfileLookup::Unavailable;
    };
    linkedin_profile(&http, &api_base, &token).await
}

pub(super) async fn linkedin_profile(http: &Client, api_base: &str, token: &str) -> ProfileLookup {
    let Some(url) = provider_endpoint(api_base, "v2/userinfo", &["api.linkedin.com"]) else {
        return ProfileLookup::Unavailable;
    };
    let Ok(response) = http.get(url).bearer_auth(token).send().await else {
        return ProfileLookup::Unavailable;
    };
    if response.status() == reqwest::StatusCode::UNAUTHORIZED {
        return ProfileLookup::Rejected;
    }
    let Ok(response) = response.error_for_status() else {
        return ProfileLookup::Unavailable;
    };
    match response.json::<UserInfo>().await {
        Ok(profile) => ProfileLookup::Found {
            name: profile.name.filter(|name| !name.is_empty()),
            picture: profile_picture(profile.picture, api_base),
        },
        Err(_) => ProfileLookup::Unavailable,
    }
}

pub(crate) async fn exchange(code: &str, threads: bool) -> Option<Profile> {
    let target = delivery_target(threads)?;
    let (client_id, secret, redirect) = oauth_credentials(threads, target)?;
    let config = laravel::config();
    let http = client().ok()?;
    if threads {
        return super::threads::exchange(http, code, &client_id, &secret, &redirect).await;
    }
    let settings = config.section::<Publishing>();
    let token_base = linkedin_token_base(settings.token_base_url.as_deref())?;
    let api_base = linkedin_api_base(settings.api_base_url.as_deref())?;
    linkedin_exchange(
        &http,
        code,
        &token_base,
        &api_base,
        &client_id,
        &secret,
        &redirect,
        now(),
    )
    .await
}

/// Sends the claimed `delivery` on its publisher's behalf. The publisher's access also reads the
/// post's images, which a shared post shares with everyone who may send it.
pub(super) async fn deliver(
    body: &str,
    credential: &str,
    delivery: super::access::Delivery,
    files: Vec<uuid::Uuid>,
) -> Outcome {
    deliver_with_reply(body, credential, delivery, files, None, 0).await
}

pub(super) async fn deliver_thread_item(
    body: &str,
    credential: &str,
    delivery: super::access::Delivery,
    files: Vec<uuid::Uuid>,
    reply_to_id: Option<&str>,
    position: i16,
) -> Outcome {
    deliver_with_reply(body, credential, delivery, files, reply_to_id, position).await
}

async fn deliver_with_reply(
    body: &str,
    credential: &str,
    delivery: super::access::Delivery,
    files: Vec<uuid::Uuid>,
    reply_to_id: Option<&str>,
    position: i16,
) -> Outcome {
    let (id, author, subject) = (delivery.post, delivery.publisher, delivery.subject.clone());
    let subject = subject.as_str();
    match driver(author.threads) {
        "simulated" => {
            let reference = if position > 0 {
                format!("simulated:{id}:{position}")
            } else {
                format!("simulated:{id}")
            };
            return Outcome::Accepted(reference);
        }
        "linkedin" | "threads" => {}
        _ => return Outcome::Failed("disabled"),
    }
    let Ok(token) = laravel::crypt::decrypt_string(credential) else {
        return Outcome::Failed("reconnect");
    };
    let Ok(http) = client() else {
        return Outcome::Failed("disabled");
    };
    // The claim checked access before the first provider call. Image uploads and Threads
    // containers take long enough for access to be revoked, so the post itself asks again.
    let recheck = async move || super::access::recheck_delivery(delivery.clone()).await;
    if author.threads {
        return super::threads::publish(&http, &token, subject, body, author, &files, reply_to_id, recheck).await;
    }
    let config = laravel::config();
    let settings = config.section::<Publishing>();
    let Some(api_base) = linkedin_api_base(settings.api_base_url.as_deref()) else {
        return Outcome::Failed("disabled");
    };
    let version = linkedin_version(settings.api_version.as_deref());
    linkedin_deliver(
        &http, &api_base, version, &token, subject, body, author, &files, recheck,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub(super) async fn linkedin_deliver(
    http: &Client,
    api_base: &str,
    version: &str,
    token: &str,
    subject: &str,
    body: &str,
    author: super::application::Author,
    files: &[uuid::Uuid],
    recheck: impl AsyncFn() -> Result<(), &'static str>,
) -> Outcome {
    let mut images = Vec::with_capacity(files.len());
    for file_chunk in files.chunks(crate::media::CONTENT_BATCH_SIZE) {
        if let Err(code) = recheck().await {
            return Outcome::Failed(code);
        }
        let uploads = match linkedin_initialize_uploads(http, api_base, version, token, subject, file_chunk.len()).await
        {
            Ok(uploads) => uploads,
            Err(code) => return Outcome::Failed(code),
        };
        // Sending the image bytes is a provider step of its own, so access is checked again first.
        if let Err(code) = recheck().await {
            return Outcome::Failed(code);
        }
        let Ok(blobs) = crate::media::contents(author, file_chunk).await else {
            return Outcome::Failed("image");
        };
        let mut in_flight = JoinSet::new();
        for ((bytes, _mime), (upload_url, _)) in blobs.into_iter().zip(uploads.iter()) {
            let http = http.clone();
            let token = token.to_owned();
            let upload_url = upload_url.clone();
            in_flight.spawn(async move { linkedin_put_image_bytes(&http, &token, upload_url, bytes).await });
        }
        while let Some(joined) = in_flight.join_next().await {
            match joined {
                Ok(Ok(())) => {}
                Ok(Err(code)) => {
                    in_flight.abort_all();
                    return Outcome::Failed(code);
                }
                Err(_) => {
                    in_flight.abort_all();
                    return Outcome::Failed("image");
                }
            }
        }
        images.extend(uploads.into_iter().map(|(_, image)| image));
    }
    if let Err(code) = recheck().await {
        return Outcome::Failed(code);
    }
    linkedin_publish(http, api_base, version, token, subject, body, &images).await
}

async fn linkedin_initialize_uploads(
    http: &Client,
    api_base: &str,
    version: &str,
    token: &str,
    subject: &str,
    count: usize,
) -> Result<Vec<(Url, String)>, &'static str> {
    let mut uploads: Vec<Option<(Url, String)>> = vec![None; count];
    let mut in_flight = JoinSet::new();
    let mut next_index = 0;
    loop {
        while in_flight.len() < MAX_CONCURRENCY && next_index < count {
            let index = next_index;
            next_index += 1;
            let http = http.clone();
            let api_base = api_base.to_owned();
            let version = version.to_owned();
            let token = token.to_owned();
            let subject = subject.to_owned();
            in_flight.spawn(async move {
                let upload = linkedin_initialize_upload(&http, &api_base, &version, &token, &subject)
                    .await
                    .ok_or("image")?;
                Ok::<(usize, (Url, String)), &'static str>((index, upload))
            });
        }
        let Some(joined) = in_flight.join_next().await else {
            break;
        };
        match joined {
            Ok(Ok((index, upload))) => uploads[index] = Some(upload),
            Ok(Err(code)) => {
                in_flight.abort_all();
                return Err(code);
            }
            Err(_) => {
                in_flight.abort_all();
                return Err("image");
            }
        }
    }
    uploads.into_iter().map(|upload| upload.ok_or("image")).collect()
}

pub(super) async fn linkedin_publish(
    http: &Client,
    api_base: &str,
    version: &str,
    token: &str,
    subject: &str,
    body: &str,
    images: &[String],
) -> Outcome {
    let Some(url) = provider_endpoint(api_base, "rest/posts", &["api.linkedin.com"]) else {
        return Outcome::Failed("disabled");
    };
    let mut payload = json!({
        "author": format!("urn:li:person:{subject}"),
        "commentary": body,
        "visibility": "PUBLIC",
        "distribution": {
            "feedDistribution": "MAIN_FEED",
            "targetEntities": [],
            "thirdPartyDistributionChannels": []
        },
        "lifecycleState": "PUBLISHED",
        "isReshareDisabledByAuthor": false
    });
    match images {
        [] => {}
        [image] => payload["content"] = json!({"media": {"id": image}}),
        images => {
            let images: Vec<_> = images.iter().map(|id| json!({"id": id})).collect();
            payload["content"] = json!({"multiImage": {"images": images}});
        }
    }
    let result = http
        .post(url)
        .bearer_auth(token)
        .header("Linkedin-Version", version)
        .header("X-Restli-Protocol-Version", "2.0.0")
        .json(&payload)
        .send()
        .await;
    let Ok(response) = result else {
        return Outcome::Uncertain;
    };
    match response.status().as_u16() {
        201 => response
            .headers()
            .get("x-restli-id")
            .and_then(|v| v.to_str().ok())
            .filter(|v| !v.is_empty())
            .map(|v| Outcome::Accepted(v.to_owned()))
            .unwrap_or(Outcome::Uncertain),
        401 | 403 => Outcome::Failed("reconnect"),
        429 => Outcome::Throttled,
        400 | 422 => Outcome::Failed("rejected"),
        _ => Outcome::Uncertain,
    }
}

#[cfg(test)]
pub(super) async fn linkedin_upload_image(
    http: &Client,
    api_base: &str,
    version: &str,
    token: &str,
    subject: &str,
    bytes: Vec<u8>,
    recheck: &impl AsyncFn() -> Result<(), &'static str>,
) -> Result<String, &'static str> {
    let (upload_url, image) = linkedin_initialize_upload(http, api_base, version, token, subject)
        .await
        .ok_or("image")?;
    // Sending the image is a provider step of its own, so it asks again first.
    recheck().await?;
    linkedin_put_image_bytes(http, token, upload_url, bytes).await?;
    Ok(image)
}

async fn linkedin_put_image_bytes(
    http: &Client,
    token: &str,
    upload_url: Url,
    bytes: Vec<u8>,
) -> Result<(), &'static str> {
    let sent = http
        .put(upload_url)
        .bearer_auth(token)
        .header("content-type", "application/octet-stream")
        .body(bytes)
        .send()
        .await
        .map_err(|_| "image")?;
    if !sent.status().is_success() {
        return Err("image");
    }
    Ok(())
}

/// Asks LinkedIn where to send an image: the upload URL, checked against the configured origin,
/// and the image's id.
async fn linkedin_initialize_upload(
    http: &Client,
    api_base: &str,
    version: &str,
    token: &str,
    subject: &str,
) -> Option<(Url, String)> {
    let mut url = provider_endpoint(api_base, "rest/images", &["api.linkedin.com"])?;
    url.query_pairs_mut().append_pair("action", "initializeUpload");
    let response = http
        .post(url)
        .bearer_auth(token)
        .header("Linkedin-Version", version)
        .header("X-Restli-Protocol-Version", "2.0.0")
        .json(&json!({
            "initializeUploadRequest": {"owner": format!("urn:li:person:{subject}")}
        }))
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json::<serde_json::Value>()
        .await
        .ok()?;
    let value = &response["value"];
    let upload_url = Url::parse(value["uploadUrl"].as_str()?).ok()?;
    let api_url = configured_base(api_base, &["api.linkedin.com"])?;
    let local_upload = is_local_host(upload_url.host_str()?)
        && upload_url.scheme() == "http"
        && upload_url.origin() == api_url.origin();
    let linkedin_upload = upload_url.scheme() == "https"
        && upload_url
            .host_str()
            .is_some_and(|host| host == "linkedin.com" || host.ends_with(".linkedin.com"));
    if !local_upload && !linkedin_upload {
        return None;
    }
    Some((upload_url, value["image"].as_str()?.to_owned()))
}
