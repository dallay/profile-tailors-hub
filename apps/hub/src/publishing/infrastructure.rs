use super::{domain::Outcome, now};
use crate::config::services::Publishing;
use laravel::config::app::Environment;
use reqwest::{Client, redirect::Policy};
use serde::Deserialize;
use serde_json::json;

pub(crate) fn driver(threads: bool) -> &'static str {
    let config = laravel::config();
    if threads {
        let settings = config.section::<crate::config::services::Threads>();
        return match settings.driver.as_deref() {
            Some("simulated") if matches!(config.app.env, Environment::Local | Environment::Testing) => "simulated",
            Some("threads")
                if [&settings.client_id, &settings.secret, &settings.redirect]
                    .iter()
                    .all(|v| v.as_ref().is_some_and(|s| !s.is_empty())) =>
            {
                "threads"
            }
            _ => "disabled",
        };
    }
    let settings = config.section::<Publishing>();
    match settings.driver.as_deref() {
        Some("simulated") if matches!(config.app.env, Environment::Local | Environment::Testing) => "simulated",
        Some("linkedin")
            if [&settings.client_id, &settings.secret, &settings.redirect]
                .iter()
                .all(|v| v.as_ref().is_some_and(|s| !s.is_empty())) =>
        {
            "linkedin"
        }
        _ => "disabled",
    }
}

fn client() -> Result<Client, reqwest::Error> {
    Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .redirect(Policy::none())
        .build()
}

pub(crate) fn authorize(state: &str, threads: bool) -> laravel::Result<String> {
    let config = laravel::config();
    let settings = config.section::<Publishing>();
    if threads {
        return super::threads::authorize(state);
    }
    let uri = url::Url::parse_with_params(
        "https://www.linkedin.com/oauth/v2/authorization",
        [
            ("response_type", "code"),
            ("client_id", settings.client_id.as_deref().unwrap_or_default()),
            ("redirect_uri", settings.redirect.as_deref().unwrap_or_default()),
            ("state", state),
            ("scope", "openid profile w_member_social"),
        ],
    )
    .map_err(|_| laravel::abort(503))?;
    Ok(uri.to_string())
}

#[derive(Deserialize)]
struct Token {
    access_token: String,
    expires_in: i64,
}
#[derive(Deserialize)]
struct Profile {
    sub: String,
}

pub(crate) async fn exchange(code: &str, threads: bool) -> Option<(String, String, i64)> {
    let config = laravel::config();
    let settings = config.section::<Publishing>();
    let http = client().ok()?;
    if threads {
        return super::threads::exchange(http, code).await;
    }
    let token = http
        .post("https://www.linkedin.com/oauth/v2/accessToken")
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", code),
            ("client_id", settings.client_id.as_deref()?),
            ("client_secret", settings.secret.as_deref()?),
            ("redirect_uri", settings.redirect.as_deref()?),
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
        .get("https://api.linkedin.com/v2/userinfo")
        .bearer_auth(&token.access_token)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json::<Profile>()
        .await
        .ok()?;
    Some((profile.sub, token.access_token, now().checked_add(token.expires_in)?))
}

pub(super) async fn deliver(
    id: u64,
    subject: &str,
    body: &str,
    credential: &str,
    author: super::application::Author,
    file: Option<u64>,
) -> Outcome {
    match driver(author.threads) {
        "simulated" => return Outcome::Accepted(format!("simulated:{id}")),
        "linkedin" | "threads" => {}
        _ => return Outcome::Failed("disabled"),
    }
    let Ok(token) = laravel::crypt::decrypt_string(credential) else {
        return Outcome::Failed("reconnect");
    };
    let Ok(http) = client() else {
        return Outcome::Failed("disabled");
    };
    if author.threads {
        return super::threads::publish(&http, &token, body, author, file).await;
    }
    let mut share = json!({"shareCommentary":{"text":body},"shareMediaCategory":"NONE"});
    if let Some(file) = file {
        let Ok((bytes, mime)) = crate::media::content(author, file).await else {
            return Outcome::Failed("image");
        };
        let Some(asset) = upload_image(&http, &token, subject, bytes, &mime).await else {
            return Outcome::Failed("image");
        };
        share["shareMediaCategory"] = json!("IMAGE");
        share["media"] = json!([{"status":"READY","media":asset}]);
    }
    let result = http
        .post("https://api.linkedin.com/v2/ugcPosts")
        .bearer_auth(token)
        .header("X-Restli-Protocol-Version", "2.0.0")
        .json(&json!({
          "author":format!("urn:li:person:{subject}"),"lifecycleState":"PUBLISHED",
          "specificContent":{"com.linkedin.ugc.ShareContent":share},
          "visibility":{"com.linkedin.ugc.MemberNetworkVisibility":"PUBLIC"}
        }))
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

async fn upload_image(http: &Client, token: &str, subject: &str, bytes: Vec<u8>, mime: &str) -> Option<String> {
    let response = http
        .post("https://api.linkedin.com/v2/assets?action=registerUpload")
        .bearer_auth(token)
        .header("X-Restli-Protocol-Version", "2.0.0")
        .json(&json!({
            "registerUploadRequest":{"recipes":["urn:li:digitalmediaRecipe:feedshare-image"],
            "owner":format!("urn:li:person:{subject}"),
            "serviceRelationships":[{"relationshipType":"OWNER","identifier":"urn:li:userGeneratedContent"}]}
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
    let target =
        value["uploadMechanism"]["com.linkedin.digitalmedia.uploading.MediaUploadHttpRequest"]["uploadUrl"].as_str()?;
    let url = url::Url::parse(target).ok()?;
    if url.scheme() != "https" || !url.host_str()?.ends_with(".linkedin.com") {
        return None;
    }
    let upload = http
        .put(url)
        .bearer_auth(token)
        .header("content-type", mime)
        .body(bytes)
        .send()
        .await
        .ok()?;
    if !upload.status().is_success() {
        return None;
    }
    Some(value["asset"].as_str()?.to_owned())
}
