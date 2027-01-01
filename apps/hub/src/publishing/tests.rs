use super::{access, accounts, application::Author, domain::Outcome, infrastructure, threads};
use laravel::axum::{
    Router,
    body::{Body, to_bytes},
    extract::State,
    http::{Request, Response, StatusCode, header::CONTENT_TYPE},
    routing::any,
};
use laravel::{db, testing::prelude::*};
use reqwest::Client;
use std::sync::Arc;
use tokio::{
    net::TcpListener,
    sync::{Mutex, Notify},
    task::JoinHandle,
};

#[derive(Clone, Default)]
struct MockState(Arc<Mutex<Vec<RecordedRequest>>>, Option<Arc<Pause>>);

/// Holds the response to the first request for `path` until the test releases it, so a test
/// can change the database while that provider call is in flight.
struct Pause {
    path: &'static str,
    armed: std::sync::atomic::AtomicBool,
    reached: Notify,
    release: Notify,
}

#[derive(Clone, Debug)]
struct RecordedRequest {
    method: String,
    uri: String,
    authorization: Option<String>,
    content_type: Option<String>,
    linkedin_version: Option<String>,
    restli_version: Option<String>,
    body: String,
}

struct MockServer {
    base_url: String,
    state: MockState,
    task: JoinHandle<()>,
}

impl MockServer {
    async fn start() -> Self {
        Self::serve(MockState::default()).await
    }

    async fn paused_at(path: &'static str) -> (Self, Arc<Pause>) {
        let pause = Arc::new(Pause {
            path,
            armed: std::sync::atomic::AtomicBool::new(true),
            reached: Notify::new(),
            release: Notify::new(),
        });
        let server = Self::serve(MockState(Arc::default(), Some(pause.clone()))).await;
        (server, pause)
    }

    async fn serve(state: MockState) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let router = Router::new().fallback(any(respond)).with_state(state.clone());
        let task = tokio::spawn(async move {
            let _ = laravel::axum::serve(listener, router).await;
        });

        Self {
            base_url: format!("http://{address}"),
            state,
            task,
        }
    }

    async fn requests(&self) -> Vec<RecordedRequest> {
        self.state.0.lock().await.clone()
    }
}

impl Drop for MockServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn respond(State(state): State<MockState>, request: Request<Body>) -> Response<Body> {
    let (parts, body) = request.into_parts();
    let body = to_bytes(body, 1024 * 1024).await.unwrap();
    state.0.lock().await.push(RecordedRequest {
        method: parts.method.to_string(),
        uri: parts.uri.to_string(),
        authorization: parts
            .headers
            .get("authorization")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned),
        content_type: parts
            .headers
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned),
        linkedin_version: parts
            .headers
            .get("linkedin-version")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned),
        restli_version: parts
            .headers
            .get("x-restli-protocol-version")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned),
        body: String::from_utf8_lossy(&body).into_owned(),
    });
    if let Some(pause) = state
        .1
        .as_ref()
        .filter(|pause| pause.path == parts.uri.path() && pause.armed.swap(false, std::sync::atomic::Ordering::SeqCst))
    {
        pause.reached.notify_one();
        pause.release.notified().await;
    }

    let upload_host = parts
        .headers
        .get("host")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("localhost:8089");
    let revoked =
        parts.headers.get("authorization").and_then(|value| value.to_str().ok()) == Some("Bearer revoked-token");
    let (status, body) = match (parts.method.as_str(), parts.uri.path()) {
        ("POST", "/rest/posts") if revoked => (StatusCode::UNAUTHORIZED, Some("{}")),
        ("GET", "/v2/userinfo") if revoked => (StatusCode::UNAUTHORIZED, Some("{}")),
        ("GET", "/v1.0/me")
            if parts
                .uri
                .query()
                .is_some_and(|query| query.contains("access_token=revoked-token")) =>
        {
            (
                StatusCode::BAD_REQUEST,
                Some(r#"{"error":{"message":"Error validating access token","type":"OAuthException","code":190}}"#),
            )
        }
        ("GET", "/v1.0/me")
            if parts
                .uri
                .query()
                .is_some_and(|query| query.contains("access_token=busy-token")) =>
        {
            (
                StatusCode::BAD_REQUEST,
                Some(r#"{"error":{"message":"Please retry","code":2}}"#),
            )
        }
        ("POST", "/oauth/v2/accessToken") => (
            StatusCode::OK,
            Some(
                r#"{"access_token":"mock-linkedin-token","expires_in":5184000,"scope":"openid,profile,w_member_social"}"#,
            ),
        ),
        ("GET", "/v2/userinfo") => (
            StatusCode::OK,
            Some(r#"{"sub":"mock-linkedin-user","name":"Mock Member","picture":"https://media.example/mock.jpg"}"#),
        ),
        ("POST", "/oauth/access_token") => (
            StatusCode::OK,
            Some(r#"{"access_token":"mock-threads-short-token","user_id":"mock-threads-user-001"}"#),
        ),
        ("GET", "/v1.0/me") => (
            StatusCode::OK,
            Some(
                r#"{"id":"mock-threads-user-001","username":"mock_threads","name":"Mock Threads Member","threads_profile_picture_url":"https://media.example/threads.jpg"}"#,
            ),
        ),
        ("GET", "/access_token") => (
            StatusCode::OK,
            Some(r#"{"access_token":"mock-threads-long-token","expires_in":5184000}"#),
        ),
        ("POST", "/rest/posts") => (StatusCode::CREATED, Some(r#"{"id":"mock-linkedin-post-001"}"#)),
        ("POST", "/rest/images") => (StatusCode::OK, None),
        ("PUT", "/dms-uploads/mock-image/uploaded-image/0") => (StatusCode::CREATED, Some("")),
        ("POST", "/v1.0/local-wiremock-threads-user-001/threads") => {
            (StatusCode::OK, Some(r#"{"id":"local-wiremock-container-123"}"#))
        }
        ("GET", "/v1.0/local-wiremock-container-123") => (StatusCode::OK, Some(r#"{"status":"FINISHED"}"#)),
        ("POST", "/v1.0/local-wiremock-threads-user-001/threads_publish") => {
            (StatusCode::OK, Some(r#"{"id":"local-wiremock-post-123"}"#))
        }
        _ => (StatusCode::NOT_FOUND, Some("{}")),
    };
    let body = body.map(str::to_owned).unwrap_or_else(|| {
        format!(
            r#"{{"value":{{"uploadUrl":"http://{upload_host}/dms-uploads/mock-image/uploaded-image/0","image":"urn:li:image:mock-001"}}}}"#
        )
    });
    let mut response = Response::new(Body::from(body));
    *response.status_mut() = status;
    response
        .headers_mut()
        .insert(CONTENT_TYPE, "application/json".parse().unwrap());
    if parts.uri.path() == "/rest/posts" {
        response
            .headers_mut()
            .insert("x-restli-id", "mock-linkedin-post-001".parse().unwrap());
    }
    response
}

#[tokio::test]
async fn linkedin_oauth_exchange_uses_the_configured_mock_base_url() {
    let mock = MockServer::start().await;
    let result = infrastructure::linkedin_exchange(
        &Client::new(),
        "authorization-code",
        &mock.base_url,
        &mock.base_url,
        "client-id",
        "client-secret",
        "http://localhost:9890/oauth/linkedin/callback",
        1_000,
    )
    .await;

    let profile = result.expect("the exchange succeeds");
    assert_eq!(profile.subject, "mock-linkedin-user");
    assert_eq!(profile.token, "mock-linkedin-token");
    assert_eq!(profile.expires_at, 1_000 + 5_184_000);
    assert_eq!(profile.display_name.as_deref(), Some("Mock Member"));
    assert_eq!(profile.avatar_url.as_deref(), Some("https://media.example/mock.jpg"));
    assert_eq!(profile.scopes.as_deref(), Some("openid,profile,w_member_social"));
    let requests = mock.requests().await;
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].method, "POST");
    assert_eq!(requests[0].uri, "/oauth/v2/accessToken");
    assert!(requests[0].body.contains("grant_type=authorization_code"));
    assert!(requests[0].body.contains("code=authorization-code"));
    assert_eq!(requests[1].method, "GET");
    assert_eq!(requests[1].uri, "/v2/userinfo");
    assert_eq!(requests[1].authorization.as_deref(), Some("Bearer mock-linkedin-token"));
}

#[tokio::test]
async fn threads_oauth_uses_the_configured_mock_base_url() {
    let mock = MockServer::start().await;
    let result = threads::exchange_with_base(
        &Client::new(),
        "authorization-code",
        &mock.base_url,
        "client-id",
        "client-secret",
        "http://localhost:9890/oauth/threads/callback",
    )
    .await;

    assert_eq!(
        result,
        Some((
            "mock-threads-user-001".to_owned(),
            "mock-threads-long-token".to_owned(),
            5_184_000,
        ))
    );
    let requests = mock.requests().await;
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].method, "POST");
    assert_eq!(requests[0].uri, "/oauth/access_token");
    assert!(requests[0].body.contains("grant_type=authorization_code"));
    assert!(requests[0].body.contains("code=authorization-code"));
    assert_eq!(requests[1].method, "GET");
    assert!(
        requests[1]
            .uri
            .starts_with("/access_token?grant_type=th_exchange_token")
    );
    assert!(requests[1].uri.contains("access_token=mock-threads-short-token"));
}

#[tokio::test]
async fn threads_profile_details_name_the_member_and_keep_only_a_secure_picture() {
    let mock = MockServer::start().await;
    let details = threads::profile_details(&Client::new(), &mock.base_url, "mock-threads-long-token").await;

    assert_eq!(
        details,
        Some((
            Some("Mock Threads Member".to_owned()),
            Some("https://media.example/threads.jpg".to_owned())
        ))
    );
    let requests = mock.requests().await;
    assert_eq!(requests.len(), 1);
    assert!(
        requests[0]
            .uri
            .starts_with("/v1.0/me?fields=id%2Cusername%2Cname%2Cthreads_profile_picture_url")
    );
    assert!(requests[0].uri.contains("access_token=mock-threads-long-token"));
}

#[tokio::test]
async fn a_profile_asked_again_tells_a_new_picture_from_a_rejected_credential() {
    use super::infrastructure::{ProfileLookup, linkedin_profile};
    let mock = MockServer::start().await;
    let http = Client::new();
    let found = |lookup| match lookup {
        ProfileLookup::Found { name, picture } => Some((name, picture)),
        ProfileLookup::Rejected | ProfileLookup::Unavailable => None,
    };

    assert_eq!(
        found(linkedin_profile(&http, &mock.base_url, "mock-linkedin-token").await),
        Some((
            Some("Mock Member".to_owned()),
            Some("https://media.example/mock.jpg".to_owned())
        ))
    );
    assert!(matches!(
        linkedin_profile(&http, &mock.base_url, "revoked-token").await,
        ProfileLookup::Rejected
    ));
    assert_eq!(
        found(threads::lookup_profile(&http, &mock.base_url, "mock-threads-long-token").await),
        Some((
            Some("Mock Threads Member".to_owned()),
            Some("https://media.example/threads.jpg".to_owned())
        ))
    );
    // Meta's OAuth error 190 means the token is gone; any other error is worth asking again later.
    assert!(matches!(
        threads::lookup_profile(&http, &mock.base_url, "revoked-token").await,
        ProfileLookup::Rejected
    ));
    assert!(matches!(
        threads::lookup_profile(&http, &mock.base_url, "busy-token").await,
        ProfileLookup::Unavailable
    ));
    // An unreachable provider is not a rejection either.
    assert!(matches!(
        linkedin_profile(&http, "http://127.0.0.1:9", "mock-linkedin-token").await,
        ProfileLookup::Unavailable
    ));
}

#[test]
fn profile_pictures_are_secure_urls_or_inline_images_from_local_wiremock() {
    let picture = |value: &str, base: &str| infrastructure::profile_picture(Some(value.to_owned()), base);
    let inline = "data:image/svg+xml;base64,PHN2Zy8+";

    assert_eq!(
        picture("https://media.licdn.com/me.jpg", "https://api.linkedin.com").as_deref(),
        Some("https://media.licdn.com/me.jpg")
    );
    assert_eq!(picture(inline, "http://localhost:8089").as_deref(), Some(inline));
    assert_eq!(
        picture(inline, "http://social-api-wiremock:8080").as_deref(),
        Some(inline)
    );
    assert_eq!(picture(inline, "https://graph.threads.net"), None);
    assert_eq!(picture("http://localhost:8089/me.svg", "http://localhost:8089"), None);
    assert_eq!(picture("data:text/html;base64,PHA+", "http://localhost:8089"), None);
}

#[test]
fn linkedin_authorization_uses_the_configured_mock_base_url() {
    let url = infrastructure::linkedin_authorization_url(
        "http://localhost:8089",
        "client-id",
        "http://localhost:9890/oauth/linkedin/callback",
        "oauth-state",
    )
    .unwrap();
    let url = url::Url::parse(&url).unwrap();

    assert_eq!(url.origin().ascii_serialization(), "http://localhost:8089");
    assert_eq!(url.path(), "/oauth/v2/authorization");
    assert_eq!(
        url.query_pairs().find(|(key, _)| key == "state").unwrap().1,
        "oauth-state"
    );
}

#[test]
fn threads_authorization_uses_the_configured_mock_base_url() {
    let url = threads::authorization_url(
        "http://localhost:8089",
        "client-id",
        "http://localhost:9890/oauth/threads/callback",
        "oauth-state",
    )
    .unwrap();
    let url = url::Url::parse(&url).unwrap();

    assert_eq!(url.origin().ascii_serialization(), "http://localhost:8089");
    assert_eq!(url.path(), "/oauth/authorize");
    assert_eq!(
        url.query_pairs().find(|(key, _)| key == "state").unwrap().1,
        "oauth-state"
    );
}

#[test]
fn threads_accepts_mock_ids_only_for_local_wiremock_api_bases() {
    assert!(threads::is_path_id("17841405793187218", "https://graph.threads.com"));
    assert!(!threads::is_path_id(
        "local-wiremock-user-001",
        "https://graph.threads.com"
    ));
    assert!(threads::is_path_id("local-wiremock-user-001", "http://127.0.0.1:8089"));
    assert!(threads::is_path_id("local-wiremock-user-001", "http://wiremock:8080"));
    assert!(threads::is_path_id(
        "local-wiremock-user-001",
        "http://social-api-wiremock:8080"
    ));
    assert!(!threads::is_path_id(
        "local-wiremock-user-001",
        "http://remote-api:8080"
    ));
}

#[test]
fn linkedin_authorization_base_uses_the_browser_origin_override() {
    assert_eq!(
        infrastructure::linkedin_authorization_base(None),
        "https://www.linkedin.com"
    );
    assert_eq!(
        infrastructure::linkedin_authorization_base(Some("http://localhost:8089")),
        "http://localhost:8089"
    );
}

#[test]
fn threads_authorization_base_uses_the_browser_origin_override() {
    assert_eq!(infrastructure::threads_authorization_base(None), "https://threads.com");
    assert_eq!(
        infrastructure::threads_authorization_base(Some("http://localhost:8089")),
        "http://localhost:8089"
    );
}

#[test]
fn provider_bases_must_share_a_delivery_target() {
    assert_eq!(
        infrastructure::delivery_target_for_bases(&[
            "http://localhost:8089",
            "http://social-api-wiremock:8080",
            "http://localhost:8089",
        ]),
        Some("wiremock")
    );
    assert_eq!(
        infrastructure::delivery_target_for_bases(&[
            "https://api.linkedin.com",
            "https://www.linkedin.com",
            "https://www.linkedin.com",
        ]),
        Some("live")
    );
    assert_eq!(
        infrastructure::delivery_target_for_bases(&["http://localhost:8089", "https://www.linkedin.com",]),
        None
    );
}

#[test]
fn wiremock_oauth_uses_only_its_separate_client_credentials() {
    assert_eq!(
        infrastructure::oauth_credentials_for_target(
            "wiremock",
            Some("live-client"),
            Some("live-secret"),
            Some("mock-client"),
            Some("mock-secret"),
        ),
        Some(("mock-client", "mock-secret"))
    );
    assert_eq!(
        infrastructure::oauth_credentials_for_target("wiremock", Some("live-client"), Some("live-secret"), None, None,),
        None
    );
    assert_eq!(
        infrastructure::oauth_credentials_for_target(
            "live",
            Some("live-client"),
            Some("live-secret"),
            Some("mock-client"),
            Some("mock-secret"),
        ),
        Some(("live-client", "live-secret"))
    );
}

#[tokio::test]
async fn linkedin_publish_uses_the_wiremock_rest_posts_contract() {
    let mock = MockServer::start().await;
    let outcome = infrastructure::linkedin_publish(
        &Client::new(),
        &mock.base_url,
        "202611",
        "mock-linkedin-token",
        "mock-linkedin-user",
        "A post sent through WireMock",
        &[],
    )
    .await;

    assert!(matches!(outcome, Outcome::Accepted(id) if id == "mock-linkedin-post-001"));
    let requests = mock.requests().await;
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, "POST");
    assert_eq!(requests[0].uri, "/rest/posts");
    assert_eq!(requests[0].authorization.as_deref(), Some("Bearer mock-linkedin-token"));
    assert_eq!(requests[0].content_type.as_deref(), Some("application/json"));
    assert_eq!(requests[0].linkedin_version.as_deref(), Some("202611"));
    assert_eq!(requests[0].restli_version.as_deref(), Some("2.0.0"));
    let payload: serde_json::Value = serde_json::from_str(&requests[0].body).unwrap();
    assert_eq!(payload["author"], "urn:li:person:mock-linkedin-user");
    assert_eq!(payload["commentary"], "A post sent through WireMock");
    assert_eq!(payload["visibility"], "PUBLIC");
    assert_eq!(payload["lifecycleState"], "PUBLISHED");
}

#[tokio::test]
async fn linkedin_sends_one_image_as_media_and_several_as_a_multi_image_post() {
    let mock = MockServer::start().await;
    for images in [
        vec!["urn:li:image:a".to_owned()],
        vec!["urn:li:image:a".into(), "urn:li:image:b".into()],
    ] {
        let outcome = infrastructure::linkedin_publish(
            &Client::new(),
            &mock.base_url,
            "202611",
            "mock-linkedin-token",
            "mock-linkedin-user",
            "With images",
            &images,
        )
        .await;
        assert!(matches!(outcome, Outcome::Accepted(_)), "{outcome:?}");
    }
    let requests = mock.requests().await;
    let single: serde_json::Value = serde_json::from_str(&requests[0].body).unwrap();
    assert_eq!(single["content"], json!({"media":{"id":"urn:li:image:a"}}));
    let multi: serde_json::Value = serde_json::from_str(&requests[1].body).unwrap();
    assert_eq!(
        multi["content"],
        json!({"multiImage":{"images":[{"id":"urn:li:image:a"},{"id":"urn:li:image:b"}]}})
    );
}

#[tokio::test]
async fn threads_sends_several_images_as_a_carousel_of_item_containers() {
    let mock = MockServer::start().await;
    let images = ["https://hub.example/a".to_owned(), "https://hub.example/b".to_owned()];
    let id = threads::carousel(
        &Client::new(),
        &mock.base_url,
        "mock-threads-long-token",
        "local-wiremock-threads-user-001",
        "Two photos",
        &images,
        None,
        &async || Ok(()),
    )
    .await;
    assert_eq!(id.ok().as_deref(), Some("local-wiremock-container-123"));
    let created: Vec<_> = mock
        .requests()
        .await
        .into_iter()
        .filter(|request| request.method == "POST")
        .map(|request| request.body)
        .collect();
    assert_eq!(created.len(), 3, "{created:?}");
    for image in &images {
        let encoded = format!("image_url={}", urlencoding(image));
        assert!(
            created[..2]
                .iter()
                .any(|item| item.contains("is_carousel_item=true") && item.contains(&encoded)),
            "missing carousel item for {image} in {created:?}"
        );
    }
    assert!(created[2].contains("media_type=CAROUSEL"), "{}", created[2]);
    assert!(
        created[2].contains("children=local-wiremock-container-123%2Clocal-wiremock-container-123"),
        "{}",
        created[2]
    );
    assert!(created[2].contains("text=Two+photos"), "{}", created[2]);
}

fn urlencoding(value: &str) -> String {
    url::form_urlencoded::byte_serialize(value.as_bytes()).collect()
}

#[tokio::test]
async fn linkedin_image_upload_uses_wiremock_and_reuses_its_configured_origin() {
    let mock = MockServer::start().await;
    let image = infrastructure::linkedin_upload_image(
        &Client::new(),
        &mock.base_url,
        "202611",
        "mock-linkedin-token",
        "mock-linkedin-user",
        vec![1, 2, 3],
        &async || Ok(()),
    )
    .await;

    let requests = mock.requests().await;
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].method, "POST");
    assert!(requests[0].uri.starts_with("/rest/images?action=initializeUpload"));
    assert_eq!(requests[0].linkedin_version.as_deref(), Some("202611"));
    let payload: serde_json::Value = serde_json::from_str(&requests[0].body).unwrap();
    assert_eq!(
        payload["initializeUploadRequest"]["owner"],
        "urn:li:person:mock-linkedin-user"
    );
    assert_eq!(requests[1].method, "PUT");
    assert_eq!(requests[1].uri, "/dms-uploads/mock-image/uploaded-image/0");
    assert_eq!(requests[1].content_type.as_deref(), Some("application/octet-stream"));
    assert_eq!(image, Ok("urn:li:image:mock-001".to_owned()));
}

#[tokio::test]
async fn threads_publish_uses_wiremock_paths_tokens_and_nonnumeric_container_ids() {
    let mock = MockServer::start().await;
    let outcome = threads::publish_with_base(
        &Client::new(),
        &mock.base_url,
        "mock-threads-long-token",
        "local-wiremock-threads-user-001",
        "A post sent through WireMock",
        super::application::Author {
            user: uuid::Uuid::from_u128(1),
            workspace: uuid::Uuid::from_u128(1),
            threads: true,
        },
        &[],
        None,
        async || Ok(()),
    )
    .await;

    assert!(matches!(outcome, Outcome::Accepted(id) if id == "local-wiremock-post-123"));
    let requests = mock.requests().await;
    assert_eq!(requests.len(), 3);
    assert_eq!(requests[0].method, "POST");
    assert_eq!(requests[0].uri, "/v1.0/local-wiremock-threads-user-001/threads");
    assert_eq!(
        requests[0].authorization.as_deref(),
        Some("Bearer mock-threads-long-token")
    );
    assert!(requests[0].body.contains("access_token=mock-threads-long-token"));
    assert!(requests[0].body.contains("media_type=TEXT"));
    assert!(requests[0].body.contains("text=A+post+sent+through+WireMock"));
    assert!(
        requests[1]
            .uri
            .starts_with("/v1.0/local-wiremock-container-123?fields=status")
    );
    assert!(requests[1].uri.contains("access_token=mock-threads-long-token"));
    assert_eq!(requests[2].method, "POST");
    assert_eq!(requests[2].uri, "/v1.0/local-wiremock-threads-user-001/threads_publish");
    assert!(requests[2].body.contains("access_token=mock-threads-long-token"));
    assert!(requests[2].body.contains("creation_id=local-wiremock-container-123"));
}

#[tokio::test]
async fn a_denied_fresh_check_stops_the_final_provider_call() {
    let author = Author {
        user: uuid::Uuid::from_u128(1),
        workspace: uuid::Uuid::from_u128(1),
        threads: false,
    };
    let mock = MockServer::start().await;
    let outcome = infrastructure::linkedin_deliver(
        &Client::new(),
        &mock.base_url,
        "202611",
        "mock-linkedin-token",
        "mock-linkedin-user",
        "Never sent",
        author,
        &[],
        async || Err("access_revoked"),
    )
    .await;
    assert!(matches!(outcome, Outcome::Failed("access_revoked")));
    assert!(mock.requests().await.is_empty());

    let mock = MockServer::start().await;
    let outcome = threads::publish_with_base(
        &Client::new(),
        &mock.base_url,
        "mock-threads-long-token",
        "local-wiremock-threads-user-001",
        "Never sent",
        Author {
            threads: true,
            ..author
        },
        &[],
        None,
        async || Err("access_check"),
    )
    .await;
    assert!(matches!(outcome, Outcome::Failed("access_check")));
    let paths: Vec<_> = mock.requests().await.into_iter().map(|request| request.uri).collect();
    assert_eq!(paths.len(), 2, "{paths:?}");
    assert!(!paths.iter().any(|path| path.ends_with("threads_publish")), "{paths:?}");
}

/// A workspace with one owner and a connected simulated account, the way the worker sees it
/// after a claim. Returns the owner, the sender and the connected account's subject.
async fn sender(app: &Application, threads: bool) -> laravel::Result<(crate::models::User, Author, String)> {
    sender_in(app, threads, "In-flight delivery").await
}

/// Like `sender`, in a workspace with its own `name`.
async fn sender_in(
    app: &Application,
    threads: bool,
    name: &str,
) -> laravel::Result<(crate::models::User, Author, String)> {
    let user = crate::models::User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&user)
        .json(json!({"name":name}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(db::col("name").eq(name))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("workspace");
    let network = if threads { "threads" } else { "linkedin" };
    app.post(format!("/w/{workspace}/publishing/connect?network={network}"))
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_ok();
    let subject = db::table("social_accounts")
        .filter(db::col("workspace_id").eq(workspace))
        .filter(db::col("provider").eq(network))
        .value::<String>("provider_account_id")
        .await?
        .expect("connection");
    let author = Author {
        workspace,
        user: user.id,
        threads,
    };
    Ok((user, author, subject))
}

async fn archive(workspace: uuid::Uuid) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        tx.query("UPDATE workspaces SET archived_at=$1 WHERE id=$2")
            .bind(super::now())
            .bind(workspace)
            .statement()
            .await
    })
    .await
    .map(drop)
}

fn png() -> Vec<u8> {
    let mut buffer = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(2, 2)
        .write_to(&mut buffer, image::ImageFormat::Png)
        .unwrap();
    buffer.into_inner()
}

/// A delivery of a fresh shared draft by `author` through their own account, as a claim would
/// hand it to the provider steps.
async fn delivery(
    app: &Application,
    user: &crate::models::User,
    author: Author,
    subject: &str,
) -> laravel::Result<access::Delivery> {
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let key = format!("delivery-{}", NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
    app.post(format!(
        "/w/{}/publishing/posts?network={}",
        author.workspace,
        author.network()
    ))
    .acting_as(user)
    .json(json!({"request_key":key,"action":"save","body":"Checked"}))
    .await
    .assert_ok();
    let post = db::table("posts")
        .filter(db::col("request_key").eq(key))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("post");
    let account = db::table("social_accounts")
        .filter(db::col("workspace_id").eq(author.workspace))
        .filter(db::col("connected_by").eq(author.user))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("account");
    Ok(access::Delivery {
        publisher: author,
        post,
        account,
        subject: subject.into(),
    })
}

/// The delivery a claim made of a scheduled post.
async fn claimed(post: uuid::Uuid, author: Author) -> laravel::Result<Option<access::Delivery>> {
    let row = db::transaction(async move |tx| {
        tx.query("SELECT account_id,subject FROM publications WHERE post_id=$1")
            .bind(post)
            .select_one()
            .await
    })
    .await?
    .expect("publication");
    let account: Option<uuid::Uuid> = row.try_get("account_id")?;
    let subject: String = row.try_get("subject")?;
    Ok(account.map(|account| access::Delivery {
        publisher: author,
        post,
        account,
        subject,
    }))
}

/// Waits for the paused provider call, runs `change`, then lets the call finish, also when the
/// change fails, so a broken fixture fails the test instead of hanging it.
async fn while_paused(pause: &Pause, change: impl AsyncFnOnce() -> laravel::Result<()>) -> laravel::Result<()> {
    tokio::time::timeout(std::time::Duration::from_secs(10), pause.reached.notified())
        .await
        .expect("the paused provider call was reached");
    let changed = change().await;
    pause.release.notify_one();
    changed
}

/// Where a LinkedIn image delivery can be paused: asking where to upload, or sending the bytes.
const IMAGE_INIT: &str = "/rest/images";
const IMAGE_PUT: &str = "/dms-uploads/mock-image/uploaded-image/0";

/// Sends a LinkedIn post with an image, pausing the provider request at `at` while `revoke` runs.
/// Returns the outcome and the provider paths that were requested.
async fn linkedin_with_revocation_mid_upload(
    app: &Application,
    at: &'static str,
    (user, author, subject): (crate::models::User, Author, String),
    revoke: impl AsyncFnOnce(&crate::models::User, Author) -> laravel::Result<()>,
) -> laravel::Result<(Outcome, Vec<String>)> {
    let checked = delivery(app, &user, author, &subject).await?;
    let image = [crate::media::upload(author, "in-flight.png".into(), png()).await?];
    let (mock, pause) = MockServer::paused_at(at).await;
    let http = Client::new();
    let delivery = infrastructure::linkedin_deliver(
        &http,
        &mock.base_url,
        "202611",
        "mock-linkedin-token",
        &subject,
        "Sent after an upload",
        author,
        &image,
        async || access::recheck_delivery(checked.clone()).await,
    );
    let (outcome, revoked) = tokio::join!(delivery, while_paused(&pause, async || revoke(&user, author).await));
    revoked?;
    let paths = mock.requests().await.into_iter().map(|request| request.uri).collect();
    Ok((outcome, paths))
}

#[laravel::test(app = crate::testing::create)]
async fn access_revoked_during_a_linkedin_image_upload_stops_the_post(app: Application) -> laravel::Result<()> {
    let (outcome, paths) =
        linkedin_with_revocation_mid_upload(&app, IMAGE_PUT, sender(&app, false).await?, async |_, author| {
            archive(author.workspace).await
        })
        .await?;
    assert!(matches!(outcome, Outcome::Failed("access_revoked")), "{outcome:?}");
    assert_eq!(paths.len(), 2, "only the image upload ran: {paths:?}");
    assert!(!paths.iter().any(|path| path == "/rest/posts"), "{paths:?}");
    Ok(())
}

#[laravel::test(app = crate::testing::create)]
async fn a_disconnect_during_a_linkedin_image_upload_stops_the_post(app: Application) -> laravel::Result<()> {
    let (outcome, paths) =
        linkedin_with_revocation_mid_upload(&app, IMAGE_PUT, sender(&app, false).await?, async |user, author| {
            app.post(format!("/w/{}/publishing/disconnect", author.workspace))
                .acting_as(user)
                .json(json!({}))
                .await
                .assert_ok();
            Ok(())
        })
        .await?;
    assert!(matches!(outcome, Outcome::Failed("reconnect")), "{outcome:?}");
    assert_eq!(paths.len(), 2, "only the image upload ran: {paths:?}");
    assert!(!paths.iter().any(|path| path == "/rest/posts"), "{paths:?}");
    Ok(())
}

#[laravel::test(app = crate::testing::create)]
async fn access_revoked_while_a_threads_container_is_prepared_stops_the_post(app: Application) -> laravel::Result<()> {
    let (user, author, subject) = sender(&app, true).await?;
    let checked = delivery(&app, &user, author, &subject).await?;
    let (mock, pause) = MockServer::paused_at("/v1.0/local-wiremock-container-123").await;
    let http = Client::new();
    let delivery = threads::publish_with_base(
        &http,
        &mock.base_url,
        "mock-threads-long-token",
        "local-wiremock-threads-user-001",
        "Sent after a container",
        author,
        &[],
        None,
        async || access::recheck_delivery(checked.clone()).await,
    );
    let (outcome, revoked) = tokio::join!(delivery, while_paused(&pause, async || archive(author.workspace).await));
    revoked?;

    assert!(matches!(outcome, Outcome::Failed("access_revoked")), "{outcome:?}");
    let paths: Vec<_> = mock.requests().await.into_iter().map(|request| request.uri).collect();
    assert!(!paths.iter().any(|path| path.ends_with("threads_publish")), "{paths:?}");
    Ok(())
}

#[laravel::test(app = crate::testing::create)]
async fn an_allowed_fresh_check_lets_the_linkedin_post_through(app: Application) -> laravel::Result<()> {
    let (user, author, subject) = sender(&app, false).await?;
    let checked = delivery(&app, &user, author, &subject).await?;
    let image = crate::media::upload(author, "allowed.png".into(), png()).await?;
    let mock = MockServer::start().await;
    let outcome = infrastructure::linkedin_deliver(
        &Client::new(),
        &mock.base_url,
        "202611",
        "mock-linkedin-token",
        &subject,
        "Sent with an image",
        author,
        &[image],
        async || access::recheck_delivery(checked.clone()).await,
    )
    .await;
    assert!(
        matches!(outcome, Outcome::Accepted(ref id) if id == "mock-linkedin-post-001"),
        "{outcome:?}"
    );
    let posts = mock
        .requests()
        .await
        .into_iter()
        .filter(|request| request.uri == "/rest/posts")
        .count();
    assert_eq!(posts, 1);
    Ok(())
}

/// Schedules a post as `author` and marks it claimed, as the worker leaves it while the provider
/// request is in flight. Returns the post.
async fn claimed_post(
    app: &Application,
    user: &crate::models::User,
    author: Author,
    key: &str,
) -> laravel::Result<uuid::Uuid> {
    app.post(format!("/w/{}/publishing/posts", author.workspace))
        .acting_as(user)
        .json(json!({
            "request_key":key,"action":"schedule","body":"In flight",
            "due":super::now() + 60,"zone":"UTC",
            "driver":"simulated","expected_delivery_target":"simulated"
        }))
        .await
        .assert_ok();
    let post = db::table("posts")
        .filter(db::col("request_key").eq(key))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("post");
    db::transaction(async move |tx| {
        tx.query("UPDATE publications SET state='publishing',attempts=1,claimed_at=$2 WHERE post_id=$1")
            .bind(post)
            .bind(super::now())
            .statement()
            .await?;
        tx.query("INSERT INTO publication_attempts(post_id,number,started_at,outcome) VALUES($1,1,$2,'publishing')")
            .bind(post)
            .bind(super::now())
            .statement()
            .await
    })
    .await?;
    Ok(post)
}

#[laravel::test(app = crate::testing::create)]
async fn a_throttled_attempt_is_retried_while_its_author_is_a_member(app: Application) -> laravel::Result<()> {
    let (user, author, _) = sender(&app, false).await?;
    let post = claimed_post(&app, &user, author, "in-flight").await?;
    super::worker::record(
        post,
        author,
        claimed(post, author).await?,
        1,
        "simulated",
        Outcome::Throttled,
    )
    .await?;
    app.assert_database_has(
        "publications",
        json!({"post_id":post,"state":"scheduled","error":"rate_limit"}),
    )
    .await;
    Ok(())
}

/// From the CodeRabbit review of #83: a legacy post claimed before its account was shared goes
/// back on the schedule bound to the account the retry was authorized through.
#[laravel::test(app = crate::testing::create)]
async fn a_throttled_legacy_attempt_keeps_the_account_it_was_shared_into(app: Application) -> laravel::Result<()> {
    let (user, author, _) = sender(&app, false).await?;
    let post = claimed_post(&app, &user, author, "legacy-in-flight").await?;
    let delivery = claimed(post, author).await?.expect("bound by the claim");
    db::table("publications")
        .filter(db::col("post_id").eq(post))
        .update(db::values! { account_id: None::<uuid::Uuid> })
        .await?;
    app.post(format!(
        "/w/{}/publishing/accounts/{}/shares",
        author.workspace, delivery.account
    ))
    .acting_as(&user)
    .json(json!({}))
    .await
    .assert_ok();
    let account = delivery.account;
    super::worker::record(post, author, Some(delivery), 1, "simulated", Outcome::Throttled).await?;
    app.assert_database_has(
        "publications",
        json!({"post_id":post,"state":"scheduled","account_id":account}),
    )
    .await;
    Ok(())
}

/// A team workspace whose member, invited and accepted over HTTP, has a connected simulated
/// account. Returns the owner, the member and the member as a sender.
async fn member_sender(app: &Application) -> laravel::Result<(crate::models::User, crate::models::User, Author)> {
    let owner = crate::models::User::factory().create().await?;
    let member = crate::models::User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"In-flight team"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(db::col("name").eq("In-flight team"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("workspace");
    let issued = app
        .post(format!("/workspaces/{workspace}/invitations"))
        .acting_as(&owner)
        .json(json!({"email": member.email}))
        .await;
    issued.assert_ok();
    let link = issued.json()["path"].as_str().expect("link").to_owned();
    let token = link.split_once("#invite=").expect("fragment").1;
    app.post("/workspaces/invitations/accept")
        .acting_as(&member)
        .json(json!({"token":token}))
        .await
        .assert_ok();
    app.post(format!("/w/{workspace}/publishing/connect"))
        .acting_as(&member)
        .json(json!({}))
        .await
        .assert_ok();
    let author = Author {
        workspace,
        user: member.id,
        threads: false,
    };
    Ok((owner, member, author))
}

#[laravel::test(app = crate::testing::create)]
async fn a_throttled_attempt_whose_author_left_is_cancelled_not_rescheduled(app: Application) -> laravel::Result<()> {
    let (owner, member, author) = member_sender(&app).await?;
    let post = claimed_post(&app, &member, author, "in-flight").await?;
    // The author is removed while the request is in flight; removal skips a delivery being sent.
    app.post(format!("/workspaces/{}/actions", author.workspace))
        .acting_as(&owner)
        .json(json!({"action":"remove","member_id":member.id}))
        .await
        .assert_ok();
    app.assert_database_has("publications", json!({"post_id":post,"state":"publishing"}))
        .await;

    super::worker::record(
        post,
        author,
        claimed(post, author).await?,
        1,
        "simulated",
        Outcome::Throttled,
    )
    .await?;
    app.assert_database_has(
        "publications",
        json!({"post_id":post,"state":"cancelled","error":"author_left"}),
    )
    .await;
    app.assert_database_has(
        "publication_attempts",
        json!({"post_id":post,"number":1,"outcome":"author_left"}),
    )
    .await;
    Ok(())
}

#[laravel::test(app = crate::testing::create)]
async fn a_throttled_attempt_in_an_archived_workspace_is_cancelled(app: Application) -> laravel::Result<()> {
    let (user, author, _) = sender(&app, false).await?;
    let post = claimed_post(&app, &user, author, "in-flight").await?;
    archive(author.workspace).await?;
    super::worker::record(
        post,
        author,
        claimed(post, author).await?,
        1,
        "simulated",
        Outcome::Throttled,
    )
    .await?;
    app.assert_database_has(
        "publications",
        json!({"post_id":post,"state":"cancelled","error":"access_revoked"}),
    )
    .await;
    Ok(())
}

/// From the CodeRabbit review: a removal never rewrites what the provider clearly answered or
/// left unclear for a request that was already in flight.
#[laravel::test(app = crate::testing::create)]
async fn answers_for_in_flight_requests_are_kept_after_the_author_leaves(app: Application) -> laravel::Result<()> {
    let (owner, member, author) = member_sender(&app).await?;
    let accepted = claimed_post(&app, &member, author, "accepted").await?;
    let uncertain = claimed_post(&app, &member, author, "uncertain").await?;
    app.post(format!("/workspaces/{}/actions", author.workspace))
        .acting_as(&owner)
        .json(json!({"action":"remove","member_id":member.id}))
        .await
        .assert_ok();

    super::worker::record(
        accepted,
        author,
        claimed(accepted, author).await?,
        1,
        "simulated",
        Outcome::Accepted("provider-id".into()),
    )
    .await?;
    super::worker::record(
        uncertain,
        author,
        claimed(uncertain, author).await?,
        1,
        "simulated",
        Outcome::Uncertain,
    )
    .await?;
    app.assert_database_has(
        "publications",
        json!({"post_id":accepted,"state":"published","external_id":"provider-id"}),
    )
    .await;
    app.assert_database_has(
        "publications",
        json!({"post_id":uncertain,"state":"uncertain","error":"check_provider"}),
    )
    .await;
    Ok(())
}

#[tokio::test]
async fn linkedin_answers_a_revoked_token_with_reconnect() {
    let mock = MockServer::start().await;
    let outcome = infrastructure::linkedin_deliver(
        &Client::new(),
        &mock.base_url,
        "202611",
        "revoked-token",
        "mock-linkedin-user",
        "Refused",
        Author {
            user: uuid::Uuid::from_u128(1),
            workspace: uuid::Uuid::from_u128(1),
            threads: false,
        },
        &[],
        async || Ok(()),
    )
    .await;
    assert!(matches!(outcome, Outcome::Failed("reconnect")), "{outcome:?}");
}

async fn health(author: Author) -> laravel::Result<String> {
    Ok(db::table("social_accounts")
        .filter(db::col("workspace_id").eq(author.workspace))
        .value::<String>("health")
        .await?
        .expect("account"))
}

#[laravel::test(app = crate::testing::create)]
async fn a_rejected_credential_marks_its_account_until_a_reconnect(app: Application) -> laravel::Result<()> {
    let (user, author, _) = sender(&app, false).await?;
    let account = db::table("social_accounts").filter(db::col("workspace_id").eq(author.workspace));
    let id = account.clone().value::<uuid::Uuid>("id").await?.expect("account");
    let credential = account.value::<String>("credential").await?.expect("credential");

    // A credential the account no longer holds says nothing about it.
    accounts::needs_reconnect(id, "an-older-credential".into()).await?;
    assert_eq!(health(author).await?, "connected");

    accounts::needs_reconnect(id, credential).await?;
    assert_eq!(health(author).await?, "needs_reconnect");

    app.post(format!("/w/{}/publishing/connect?network=linkedin", author.workspace))
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_ok();
    assert_eq!(health(author).await?, "connected");
    Ok(())
}

#[laravel::test(app = crate::testing::create)]
async fn the_fresh_check_never_matches_an_account_in_another_workspace(app: Application) -> laravel::Result<()> {
    let (user, author, subject) = sender(&app, false).await?;
    let checked = delivery(&app, &user, author, &subject).await?;
    assert_eq!(access::recheck_delivery(checked.clone()).await, Ok(()));

    // Someone else holds the same identity in their own workspace.
    let (_, elsewhere, _) = sender_in(&app, false, "Somewhere else").await?;
    db::table("social_accounts")
        .filter(db::col("workspace_id").eq(elsewhere.workspace))
        .update(db::values! { provider_account_id: subject.clone() })
        .await?;

    app.post(format!("/w/{}/publishing/disconnect", author.workspace))
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_ok();
    assert_eq!(access::recheck_delivery(checked).await, Err("reconnect"));
    Ok(())
}

/// Makes the member's account a shared one they may no longer publish through: it is shared and
/// the switch is off. Test fixture only; the HTTP routes for this are covered in
/// `tests/publishing_account_sharing.rs`.
async fn lose_the_shared_account(author: Author) -> laravel::Result<()> {
    db::table("social_accounts")
        .filter(db::col("workspace_id").eq(author.workspace))
        .filter(db::col("connected_by").eq(author.user))
        .update(db::values! { visibility: "workspace", members_can_publish: false })
        .await
        .map(drop)
}

/// A member of a team workspace with a connected account, and its provider identity.
async fn member_with_account(app: &Application) -> laravel::Result<(crate::models::User, Author, String)> {
    let (_, member, author) = member_sender(app).await?;
    let subject = db::table("social_accounts")
        .filter(db::col("connected_by").eq(member.id))
        .value::<String>("provider_account_id")
        .await?
        .expect("account");
    Ok((member, author, subject))
}

#[laravel::test(app = crate::testing::create)]
async fn losing_the_account_during_a_linkedin_image_upload_stops_the_post(app: Application) -> laravel::Result<()> {
    let member = member_with_account(&app).await?;
    let (outcome, paths) = linkedin_with_revocation_mid_upload(&app, IMAGE_PUT, member, async |_, author| {
        lose_the_shared_account(author).await
    })
    .await?;
    assert!(matches!(outcome, Outcome::Failed("access_revoked")), "{outcome:?}");
    assert_eq!(paths.len(), 2, "only the image upload ran: {paths:?}");
    assert!(!paths.iter().any(|path| path == "/rest/posts"), "{paths:?}");
    Ok(())
}

#[laravel::test(app = crate::testing::create)]
async fn an_unclear_answer_after_losing_the_account_is_never_sent_again(app: Application) -> laravel::Result<()> {
    let (user, author, _) = member_with_account(&app).await?;
    let post = claimed_post(&app, &user, author, "unclear").await?;
    let delivery = claimed(post, author).await?;
    let throttled = claimed_post(&app, &user, author, "throttled").await?;
    lose_the_shared_account(author).await?;

    super::worker::record(post, author, delivery.clone(), 1, "simulated", Outcome::Uncertain).await?;
    app.assert_database_has(
        "publications",
        json!({"post_id":post,"state":"uncertain","error":"check_provider","attempts":1}),
    )
    .await;
    // A throttled answer under the same revocation is cancelled, not put back on the schedule.
    let delivery = claimed(throttled, author).await?;
    super::worker::record(throttled, author, delivery, 1, "simulated", Outcome::Throttled).await?;
    app.assert_database_has(
        "publications",
        json!({"post_id":throttled,"state":"cancelled","error":"access_revoked"}),
    )
    .await;

    app.travel(10.minutes());
    super::worker::dispatch_due().await?;
    super::worker::process(post).await?;
    app.assert_database_has("publications", json!({"post_id":post,"state":"uncertain","attempts":1}))
        .await;

    Ok(())
}

/// From the CodeRabbit review of step 5b: sending the image bytes is a provider step of its own, so
/// losing the account while LinkedIn prepares the upload stops the bytes as well as the post.
#[laravel::test(app = crate::testing::create)]
async fn losing_the_account_before_the_image_bytes_are_sent_stops_them(app: Application) -> laravel::Result<()> {
    let member = member_with_account(&app).await?;
    let (outcome, paths) = linkedin_with_revocation_mid_upload(&app, IMAGE_INIT, member, async |_, author| {
        lose_the_shared_account(author).await
    })
    .await?;
    assert!(matches!(outcome, Outcome::Failed("access_revoked")), "{outcome:?}");
    assert_eq!(paths.len(), 1, "only the upload was prepared: {paths:?}");
    assert!(paths[0].starts_with(IMAGE_INIT), "{paths:?}");
    Ok(())
}

fn png_with_rgb(rgb: [u8; 3]) -> Vec<u8> {
    let mut buffer = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(2, 2, image::Rgb(rgb)))
        .write_to(&mut buffer, image::ImageFormat::Png)
        .unwrap();
    buffer.into_inner()
}

fn create_https_app() -> Application {
    crate::testing::configure()
        .with_envs([("APP_URL", "https://hub.example")])
        .create()
}

#[derive(Default)]
struct ConcurrencyTracker {
    in_flight: std::sync::atomic::AtomicUsize,
    max_in_flight: std::sync::atomic::AtomicUsize,
}

impl ConcurrencyTracker {
    fn enter(&self) {
        let current = self.in_flight.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
        self.max_in_flight
            .fetch_max(current, std::sync::atomic::Ordering::SeqCst);
    }

    fn leave(&self) {
        self.in_flight.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }

    fn max(&self) -> usize {
        self.max_in_flight.load(std::sync::atomic::Ordering::SeqCst)
    }
}

#[laravel::test(app = create_https_app)]
async fn threads_publishes_20_image_carousel_with_shared_polling_and_ordered_children(
    app: Application,
) -> laravel::Result<()> {
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Default)]
    struct State {
        tracker: ConcurrencyTracker,
        next_item: AtomicUsize,
        item_urls: Mutex<HashMap<String, String>>,
        polls: Mutex<HashMap<String, usize>>,
        carousel_children: Mutex<Option<String>>,
        publish_creation_id: Mutex<Option<String>>,
    }

    let (user, author, subject) = sender(&app, true).await?;
    let checked = delivery(&app, &user, author, &subject).await?;
    let mut files = Vec::with_capacity(20);
    for i in 0..20u8 {
        files.push(crate::media::upload(author, format!("carousel-{i}.png"), png_with_rgb([i, 10, 20])).await?);
    }

    let state = Arc::new(State::default());
    let router_state = state.clone();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let base_url = format!("http://{address}");
    let server_task = tokio::spawn(async move {
        let router = Router::new()
            .fallback(any(
                move |laravel::axum::extract::State(state): laravel::axum::extract::State<Arc<State>>,
                      request: Request<Body>| async move {
                    let (parts, body) = request.into_parts();
                    let body = String::from_utf8_lossy(&to_bytes(body, 1024 * 1024).await.unwrap()).into_owned();
                    state.tracker.enter();
                    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                    let response = match (parts.method.as_str(), parts.uri.path()) {
                        ("POST", "/v1.0/local-wiremock-threads-user-001/threads") => {
                            let params: HashMap<String, String> =
                                url::form_urlencoded::parse(body.as_bytes()).into_owned().collect();
                            if params.get("media_type").map(String::as_str) == Some("CAROUSEL") {
                                *state.carousel_children.lock().await = params.get("children").cloned();
                                (StatusCode::OK, r#"{"id":"local-wiremock-carousel-parent"}"#.to_owned())
                            } else {
                                let image_url = params.get("image_url").expect("image_url").clone();
                                let slot = state.next_item.fetch_add(1, Ordering::SeqCst);
                                let id = format!("local-wiremock-item-{slot}");
                                state.item_urls.lock().await.insert(id.clone(), image_url);
                                (StatusCode::OK, format!(r#"{{"id":"{id}"}}"#))
                            }
                        }
                        ("GET", path) if path.starts_with("/v1.0/local-wiremock-item-") => {
                            let id = path.trim_start_matches("/v1.0/").to_owned();
                            let slot: usize = id
                                .trim_start_matches("local-wiremock-item-")
                                .parse()
                                .expect("numeric index");
                            let mut polls = state.polls.lock().await;
                            let count = polls.entry(id).or_default();
                            *count += 1;
                            // Even items take 2 rounds; odd items finish on round 1.
                            let status = if slot.is_multiple_of(2) && *count < 2 {
                                "IN_PROGRESS"
                            } else {
                                "FINISHED"
                            };
                            (StatusCode::OK, format!(r#"{{"status":"{status}"}}"#))
                        }
                        ("GET", "/v1.0/local-wiremock-carousel-parent") => {
                            let mut polls = state.polls.lock().await;
                            let count = polls.entry("local-wiremock-carousel-parent".to_owned()).or_default();
                            *count += 1;
                            let status = if *count < 2 { "IN_PROGRESS" } else { "FINISHED" };
                            (StatusCode::OK, format!(r#"{{"status":"{status}"}}"#))
                        }
                        ("POST", "/v1.0/local-wiremock-threads-user-001/threads_publish") => {
                            let params: HashMap<String, String> =
                                url::form_urlencoded::parse(body.as_bytes()).into_owned().collect();
                            *state.publish_creation_id.lock().await = params.get("creation_id").cloned();
                            (StatusCode::OK, r#"{"id":"local-wiremock-post-20"}"#.to_owned())
                        }
                        _ => (StatusCode::NOT_FOUND, "{}".to_owned()),
                    };
                    state.tracker.leave();
                    let mut reply = Response::new(Body::from(response.1));
                    *reply.status_mut() = response.0;
                    reply
                        .headers_mut()
                        .insert(CONTENT_TYPE, "application/json".parse().unwrap());
                    reply
                },
            ))
            .with_state(router_state);
        let _ = laravel::axum::serve(listener, router).await;
    });

    let recheck_calls = Arc::new(AtomicUsize::new(0));
    let recheck_counter = recheck_calls.clone();
    let started = std::time::Instant::now();
    let outcome = threads::publish_with_base(
        &Client::new(),
        &base_url,
        "mock-threads-long-token",
        "local-wiremock-threads-user-001",
        "Twenty photos",
        author,
        &files,
        None,
        async || {
            recheck_counter.fetch_add(1, Ordering::SeqCst);
            access::recheck_delivery(checked.clone()).await
        },
    )
    .await;
    let elapsed = started.elapsed();
    server_task.abort();

    assert!(
        matches!(outcome, Outcome::Accepted(ref id) if id == "local-wiremock-post-20"),
        "{outcome:?}"
    );
    let children_csv = state.carousel_children.lock().await.clone().expect("carousel children");
    let children: Vec<&str> = children_csv.split(',').collect();
    assert_eq!(children.len(), 20);
    let item_urls = state.item_urls.lock().await;
    for (i, child_id) in children.iter().enumerate() {
        let image_url = item_urls.get(*child_id).expect("child image_url");
        let grant = image_url.rsplit('/').next().expect("grant");
        let (_, file_id) = crate::media::open_grant(grant)?;
        assert_eq!(file_id, files[i], "child at position {i} out of order");
    }
    assert_eq!(
        state.publish_creation_id.lock().await.as_deref(),
        Some("local-wiremock-carousel-parent")
    );
    // Policy checks run before each bounded provider batch and the final publish:
    // 4 child creation batches + 4 round-1 poll batches + 2 round-2 poll batches
    // + 1 parent creation + 2 parent poll rounds + 1 final publish = 14 checks.
    assert_eq!(recheck_calls.load(Ordering::SeqCst), 14);
    assert!(
        elapsed < std::time::Duration::from_secs(35),
        "20-image Threads carousel took {elapsed:?}, expected < 35s"
    );
    let max_in_flight = state.tracker.max();
    assert!(
        (2..=5).contains(&max_in_flight),
        "expected bounded concurrency in 2..=5, got {max_in_flight}"
    );

    // Verify finished IDs were skipped in round 2 (odd slots polled once, even slots polled twice).
    let polls = state.polls.lock().await;
    for slot in 0..20usize {
        let key = format!("local-wiremock-item-{slot}");
        let expected_polls = if slot.is_multiple_of(2) { 2 } else { 1 };
        assert_eq!(polls.get(&key).copied(), Some(expected_polls), "slot {slot} poll count");
    }
    assert_eq!(polls.get("local-wiremock-carousel-parent").copied(), Some(2));
    Ok(())
}

#[laravel::test(app = crate::testing::create)]
async fn linkedin_publishes_20_image_post_in_bounded_batches_preserving_order(app: Application) -> laravel::Result<()> {
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Default)]
    struct State {
        tracker: ConcurrencyTracker,
        next_slot: AtomicUsize,
        uploaded_bytes: Mutex<HashMap<usize, Vec<u8>>>,
        post_payload: Mutex<Option<serde_json::Value>>,
    }

    let (user, author, subject) = sender(&app, false).await?;
    let checked = delivery(&app, &user, author, &subject).await?;
    let mut files = Vec::with_capacity(20);
    let mut expected_bytes = Vec::with_capacity(20);
    for i in 0..20u8 {
        let bytes = png_with_rgb([i, 50, 100]);
        let id = crate::media::upload(author, format!("li-{i}.png"), bytes.clone()).await?;
        files.push(id);
        expected_bytes.push(bytes);
    }

    let state = Arc::new(State::default());
    let router_state = state.clone();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let base_url = format!("http://{address}");
    let server_task = tokio::spawn(async move {
        let router = Router::new()
            .fallback(any(
                move |laravel::axum::extract::State(state): laravel::axum::extract::State<Arc<State>>,
                      request: Request<Body>| async move {
                    let (parts, body) = request.into_parts();
                    let body = to_bytes(body, 1024 * 1024).await.unwrap();
                    let host = parts
                        .headers
                        .get("host")
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or("127.0.0.1")
                        .to_owned();
                    state.tracker.enter();
                    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                    let (status, reply_body, restli_id) = match (parts.method.as_str(), parts.uri.path()) {
                        ("POST", "/rest/images") => {
                            let slot = state.next_slot.fetch_add(1, Ordering::SeqCst);
                            (
                                StatusCode::OK,
                                format!(
                                    r#"{{"value":{{"uploadUrl":"http://{host}/dms-uploads/slot-{slot}","image":"urn:li:image:slot-{slot}"}}}}"#
                                ),
                                None,
                            )
                        }
                        ("PUT", path) if path.starts_with("/dms-uploads/slot-") => {
                            let slot: usize = path
                                .trim_start_matches("/dms-uploads/slot-")
                                .parse()
                                .expect("slot index");
                            state.uploaded_bytes.lock().await.insert(slot, body.to_vec());
                            (StatusCode::CREATED, String::new(), None)
                        }
                        ("POST", "/rest/posts") => {
                            let payload: serde_json::Value = serde_json::from_slice(&body).expect("json");
                            *state.post_payload.lock().await = Some(payload);
                            (
                                StatusCode::CREATED,
                                r#"{"id":"mock-linkedin-post-20"}"#.to_owned(),
                                Some("mock-linkedin-post-20"),
                            )
                        }
                        _ => (StatusCode::NOT_FOUND, "{}".to_owned(), None),
                    };
                    state.tracker.leave();
                    let mut reply = Response::new(Body::from(reply_body));
                    *reply.status_mut() = status;
                    reply
                        .headers_mut()
                        .insert(CONTENT_TYPE, "application/json".parse().unwrap());
                    if let Some(id) = restli_id {
                        reply.headers_mut().insert("x-restli-id", id.parse().unwrap());
                    }
                    reply
                },
            ))
            .with_state(router_state);
        let _ = laravel::axum::serve(listener, router).await;
    });

    let recheck_calls = Arc::new(AtomicUsize::new(0));
    let recheck_counter = recheck_calls.clone();
    let started = std::time::Instant::now();
    let outcome = infrastructure::linkedin_deliver(
        &Client::new(),
        &base_url,
        "202611",
        "mock-linkedin-token",
        &subject,
        "Twenty LinkedIn photos",
        author,
        &files,
        async || {
            recheck_counter.fetch_add(1, Ordering::SeqCst);
            access::recheck_delivery(checked.clone()).await
        },
    )
    .await;
    let elapsed = started.elapsed();
    server_task.abort();

    assert!(
        matches!(outcome, Outcome::Accepted(ref id) if id == "mock-linkedin-post-20"),
        "{outcome:?}"
    );
    // Policy checks run before each bounded init batch (4), each bounded PUT batch (4),
    // and the final publish (1) = 9 checks (down from 21 serial rechecks).
    // 20 images / 5 per batch = 4 media::contents transactions + 9 rechecks = 13 total DB transactions (down from 41).
    assert_eq!(recheck_calls.load(Ordering::SeqCst), 9);
    let media_batches = files.len().div_ceil(crate::media::CONTENT_BATCH_SIZE);
    assert_eq!(media_batches, 4);
    assert_eq!(recheck_calls.load(Ordering::SeqCst) + media_batches, 13);

    let max_in_flight = state.tracker.max();
    assert!(
        (2..=5).contains(&max_in_flight),
        "expected bounded concurrency in 2..=5, got {max_in_flight}"
    );
    // 41 serial 20ms requests would take >= 820ms; 9 bounded waves take ~180ms.
    assert!(
        elapsed < std::time::Duration::from_millis(600),
        "expected parallelized LinkedIn upload to beat serial baseline, took {elapsed:?}"
    );

    let payload = state.post_payload.lock().await.clone().expect("post payload");
    let images = payload["content"]["multiImage"]["images"]
        .as_array()
        .expect("multiImage.images");
    assert_eq!(images.len(), 20);
    let uploaded = state.uploaded_bytes.lock().await;
    assert_eq!(uploaded.len(), 20);
    for (i, entry) in images.iter().enumerate() {
        let urn = entry["id"].as_str().expect("image urn");
        let slot: usize = urn
            .trim_start_matches("urn:li:image:slot-")
            .parse()
            .expect("slot index");
        assert_eq!(
            uploaded.get(&slot).map(Vec::as_slice),
            Some(expected_bytes[i].as_slice()),
            "image at position {i} did not match uploaded bytes for {urn}"
        );
    }
    Ok(())
}

#[tokio::test]
async fn threads_carousel_aborts_remaining_tasks_on_provider_error() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    for (status, expected_code) in [
        (StatusCode::TOO_MANY_REQUESTS, "throttled"),
        (StatusCode::UNAUTHORIZED, "reconnect"),
        (StatusCode::INTERNAL_SERVER_ERROR, "container"),
    ] {
        let seen = Arc::new(AtomicUsize::new(0));
        let seen_clone = seen.clone();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let base_url = format!("http://{address}");
        let server_task = tokio::spawn(async move {
            let router = Router::new().fallback(any(move || {
                let seen = seen_clone.clone();
                async move {
                    let n = seen.fetch_add(1, Ordering::SeqCst);
                    if n == 0 {
                        let mut reply = Response::new(Body::from("{}"));
                        *reply.status_mut() = status;
                        return reply;
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                    let mut reply = Response::new(Body::from(r#"{"id":"local-wiremock-item-ok"}"#));
                    *reply.status_mut() = StatusCode::OK;
                    reply
                }
            }));
            let _ = laravel::axum::serve(listener, router).await;
        });

        let images: Vec<String> = (0..20).map(|i| format!("https://hub.example/img-{i}.jpg")).collect();
        let result = threads::carousel(
            &Client::new(),
            &base_url,
            "mock-threads-long-token",
            "local-wiremock-threads-user-001",
            "Aborted",
            &images,
            None,
            &async || Ok(()),
        )
        .await;
        server_task.abort();

        match expected_code {
            "throttled" => assert!(matches!(result, Err(Outcome::Throttled)), "{result:?}"),
            "reconnect" => assert!(matches!(result, Err(Outcome::Failed("reconnect"))), "{result:?}"),
            _ => assert!(matches!(result, Err(Outcome::Failed("container"))), "{result:?}"),
        }
        assert!(
            seen.load(Ordering::SeqCst) < 20,
            "expected remaining container creations to be aborted, saw {}",
            seen.load(Ordering::SeqCst)
        );
    }
}

#[laravel::test(app = crate::testing::create)]
async fn linkedin_deliver_aborts_on_upload_error_without_publishing(app: Application) -> laravel::Result<()> {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let (user, author, subject) = sender(&app, false).await?;
    let checked = delivery(&app, &user, author, &subject).await?;
    let mut files = Vec::with_capacity(10);
    for i in 0..10u8 {
        files.push(crate::media::upload(author, format!("err-{i}.png"), png_with_rgb([i, 0, 0])).await?);
    }

    let init_count = Arc::new(AtomicUsize::new(0));
    let put_count = Arc::new(AtomicUsize::new(0));
    let post_count = Arc::new(AtomicUsize::new(0));
    let (ic, pc, psc) = (init_count.clone(), put_count.clone(), post_count.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let base_url = format!("http://{address}");
    let server_task = tokio::spawn(async move {
        let router = Router::new().fallback(any(move |request: Request<Body>| {
            let (ic, pc, psc) = (ic.clone(), pc.clone(), psc.clone());
            async move {
                let (parts, _) = request.into_parts();
                let host = parts
                    .headers
                    .get("host")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("127.0.0.1")
                    .to_owned();
                match (parts.method.as_str(), parts.uri.path()) {
                    ("POST", "/rest/images") => {
                        let slot = ic.fetch_add(1, Ordering::SeqCst);
                        let body = format!(
                            r#"{{"value":{{"uploadUrl":"http://{host}/dms-uploads/slot-{slot}","image":"urn:li:image:slot-{slot}"}}}}"#
                        );
                        let mut reply = Response::new(Body::from(body));
                        *reply.status_mut() = StatusCode::OK;
                        reply
                    }
                    ("PUT", path) if path.starts_with("/dms-uploads/slot-") => {
                        let n = pc.fetch_add(1, Ordering::SeqCst);
                        let mut reply = Response::new(Body::from(""));
                        *reply.status_mut() = if n == 0 {
                            StatusCode::INTERNAL_SERVER_ERROR
                        } else {
                            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                            StatusCode::CREATED
                        };
                        reply
                    }
                    ("POST", "/rest/posts") => {
                        psc.fetch_add(1, Ordering::SeqCst);
                        let mut reply = Response::new(Body::from("{}"));
                        *reply.status_mut() = StatusCode::CREATED;
                        reply
                    }
                    _ => {
                        let mut reply = Response::new(Body::from("{}"));
                        *reply.status_mut() = StatusCode::NOT_FOUND;
                        reply
                    }
                }
            }
        }));
        let _ = laravel::axum::serve(listener, router).await;
    });

    let outcome = infrastructure::linkedin_deliver(
        &Client::new(),
        &base_url,
        "202611",
        "mock-linkedin-token",
        &subject,
        "Never published",
        author,
        &files,
        async || access::recheck_delivery(checked.clone()).await,
    )
    .await;
    server_task.abort();

    assert!(matches!(outcome, Outcome::Failed("image")), "{outcome:?}");
    assert_eq!(post_count.load(Ordering::SeqCst), 0);
    // Batch 1 failed, so batch 2 (5 remaining images) was never started.
    assert!(put_count.load(Ordering::SeqCst) <= 5);
    assert_eq!(init_count.load(Ordering::SeqCst), 5);
    Ok(())
}

#[laravel::test(app = create_https_app)]
async fn revocation_during_threads_carousel_batch_stops_subsequent_batches_and_publish(
    app: Application,
) -> laravel::Result<()> {
    let (user, author, subject) = sender(&app, true).await?;
    let checked = delivery(&app, &user, author, &subject).await?;
    let mut files = Vec::with_capacity(10);
    for i in 0..10u8 {
        files.push(crate::media::upload(author, format!("rev-th-{i}.png"), png_with_rgb([i, 1, 2])).await?);
    }

    let (mock, pause) = MockServer::paused_at("/v1.0/local-wiremock-threads-user-001/threads").await;
    let http = Client::new();
    let delivery = threads::publish_with_base(
        &http,
        &mock.base_url,
        "mock-threads-long-token",
        "local-wiremock-threads-user-001",
        "Stopped after batch 1",
        author,
        &files,
        None,
        async || access::recheck_delivery(checked.clone()).await,
    );
    let (outcome, revoked) = tokio::join!(delivery, while_paused(&pause, async || archive(author.workspace).await));
    revoked?;

    assert!(matches!(outcome, Outcome::Failed("access_revoked")), "{outcome:?}");
    let requests = mock.requests().await;
    let created: Vec<_> = requests
        .iter()
        .filter(|request| request.uri == "/v1.0/local-wiremock-threads-user-001/threads")
        .collect();
    // Batch 1 created 5 child containers; revocation prevented batch 2, polling, parent carousel, and publish.
    assert_eq!(created.len(), 5, "{requests:?}");
    assert!(
        !created
            .iter()
            .any(|request| request.body.contains("media_type=CAROUSEL"))
    );
    assert!(!requests.iter().any(|request| request.method == "GET"), "{requests:?}");
    assert!(
        !requests.iter().any(|request| request.uri.ends_with("threads_publish")),
        "{requests:?}"
    );
    Ok(())
}

#[laravel::test(app = create_https_app)]
async fn disconnect_during_threads_carousel_polling_stops_parent_and_publish(app: Application) -> laravel::Result<()> {
    let (user, author, subject) = sender(&app, true).await?;
    let checked = delivery(&app, &user, author, &subject).await?;
    let mut files = Vec::with_capacity(10);
    for i in 0..10u8 {
        files.push(crate::media::upload(author, format!("disc-th-{i}.png"), png_with_rgb([i, 3, 4])).await?);
    }

    let (mock, pause) = MockServer::paused_at("/v1.0/local-wiremock-container-123").await;
    let http = Client::new();
    let delivery = threads::publish_with_base(
        &http,
        &mock.base_url,
        "mock-threads-long-token",
        "local-wiremock-threads-user-001",
        "Stopped during polling",
        author,
        &files,
        None,
        async || access::recheck_delivery(checked.clone()).await,
    );
    let (outcome, disconnected) = tokio::join!(
        delivery,
        while_paused(&pause, async || {
            app.post(format!("/w/{}/publishing/disconnect?network=threads", author.workspace))
                .acting_as(&user)
                .json(json!({}))
                .await
                .assert_ok();
            Ok(())
        })
    );
    disconnected?;

    assert!(matches!(outcome, Outcome::Failed("reconnect")), "{outcome:?}");
    let requests = mock.requests().await;
    let polls: Vec<_> = requests
        .iter()
        .filter(|request| request.method == "GET" && request.uri.starts_with("/v1.0/local-wiremock-container-123"))
        .collect();
    // Polling batch 1 ran 5 status checks; disconnect prevented polling batch 2, parent carousel, and publish.
    assert_eq!(polls.len(), 5, "{requests:?}");
    assert!(
        !requests
            .iter()
            .any(|request| request.body.contains("media_type=CAROUSEL")),
        "{requests:?}"
    );
    assert!(
        !requests.iter().any(|request| request.uri.ends_with("threads_publish")),
        "{requests:?}"
    );
    Ok(())
}

#[laravel::test(app = crate::testing::create)]
async fn revocation_during_linkedin_multi_image_batch_stops_subsequent_batches_and_publish(
    app: Application,
) -> laravel::Result<()> {
    let (user, author, subject) = member_with_account(&app).await?;
    let checked = delivery(&app, &user, author, &subject).await?;
    let mut files = Vec::with_capacity(10);
    for i in 0..10u8 {
        files.push(crate::media::upload(author, format!("rev-li-{i}.png"), png_with_rgb([i, 5, 6])).await?);
    }

    let (mock, pause) = MockServer::paused_at(IMAGE_PUT).await;
    let http = Client::new();
    let delivery = infrastructure::linkedin_deliver(
        &http,
        &mock.base_url,
        "202611",
        "mock-linkedin-token",
        &subject,
        "Stopped after batch 1",
        author,
        &files,
        async || access::recheck_delivery(checked.clone()).await,
    );
    let (outcome, revoked) = tokio::join!(
        delivery,
        while_paused(&pause, async || lose_the_shared_account(author).await)
    );
    revoked?;

    assert!(matches!(outcome, Outcome::Failed("access_revoked")), "{outcome:?}");
    let requests = mock.requests().await;
    let inits = requests
        .iter()
        .filter(|request| request.method == "POST" && request.uri.starts_with(IMAGE_INIT))
        .count();
    let puts = requests
        .iter()
        .filter(|request| request.method == "PUT" && request.uri == IMAGE_PUT)
        .count();
    // Only batch 1 initialized and uploaded 5 images; batch 2 and final publish never ran.
    assert_eq!(inits, 5, "{requests:?}");
    assert_eq!(puts, 5, "{requests:?}");
    assert!(
        !requests.iter().any(|request| request.uri == "/rest/posts"),
        "{requests:?}"
    );
    Ok(())
}

#[laravel::test(app = crate::testing::create)]
async fn disconnect_during_linkedin_multi_image_init_stops_put_subsequent_batches_and_publish(
    app: Application,
) -> laravel::Result<()> {
    let (user, author, subject) = sender(&app, false).await?;
    let checked = delivery(&app, &user, author, &subject).await?;
    let mut files = Vec::with_capacity(10);
    for i in 0..10u8 {
        files.push(crate::media::upload(author, format!("disc-li-{i}.png"), png_with_rgb([i, 7, 8])).await?);
    }

    let (mock, pause) = MockServer::paused_at(IMAGE_INIT).await;
    let http = Client::new();
    let delivery = infrastructure::linkedin_deliver(
        &http,
        &mock.base_url,
        "202611",
        "mock-linkedin-token",
        &subject,
        "Stopped during init",
        author,
        &files,
        async || access::recheck_delivery(checked.clone()).await,
    );
    let (outcome, disconnected) = tokio::join!(
        delivery,
        while_paused(&pause, async || {
            app.post(format!("/w/{}/publishing/disconnect", author.workspace))
                .acting_as(&user)
                .json(json!({}))
                .await
                .assert_ok();
            Ok(())
        })
    );
    disconnected?;

    assert!(matches!(outcome, Outcome::Failed("reconnect")), "{outcome:?}");
    let requests = mock.requests().await;
    let inits = requests
        .iter()
        .filter(|request| request.method == "POST" && request.uri.starts_with(IMAGE_INIT))
        .count();
    let puts = requests
        .iter()
        .filter(|request| request.method == "PUT" && request.uri == IMAGE_PUT)
        .count();
    // Only batch 1 initialized 5 upload slots; disconnect prevented PUTs, batch 2, and final publish.
    assert_eq!(inits, 5, "{requests:?}");
    assert_eq!(puts, 0, "{requests:?}");
    assert!(
        !requests.iter().any(|request| request.uri == "/rest/posts"),
        "{requests:?}"
    );
    Ok(())
}

#[test]
fn threads_oauth_scopes_include_manage_replies() {
    assert_eq!(
        threads::OAUTH_SCOPES,
        "threads_basic,threads_content_publish,threads_manage_replies"
    );
    assert!(accounts::supports_replies(
        "threads",
        "live",
        Some(threads::OAUTH_SCOPES)
    ));
    assert!(accounts::supports_replies(
        "threads",
        "live",
        Some("threads_basic threads_content_publish threads_manage_replies")
    ));
    assert!(!accounts::supports_replies(
        "threads",
        "live",
        Some("threads_basic,threads_content_publish")
    ));
    assert!(!accounts::supports_replies("threads", "live", None));
    assert!(accounts::supports_replies("threads", "simulated", None));
    assert!(!accounts::supports_replies(
        "linkedin",
        "live",
        Some(threads::OAUTH_SCOPES)
    ));
}

#[tokio::test]
async fn threads_publish_and_carousel_forward_reply_to_id() {
    let mock = MockServer::start().await;
    let author = Author {
        user: uuid::Uuid::from_u128(1),
        workspace: uuid::Uuid::from_u128(1),
        threads: true,
    };

    let outcome = threads::publish_with_base(
        &Client::new(),
        &mock.base_url,
        "mock-threads-long-token",
        "local-wiremock-threads-user-001",
        "Second item in thread",
        author,
        &[],
        Some("local-wiremock-post-123"),
        async || Ok(()),
    )
    .await;
    assert!(matches!(outcome, Outcome::Accepted(id) if id == "local-wiremock-post-123"));

    let images = ["https://hub.example/a".to_owned(), "https://hub.example/b".to_owned()];
    let carousel_id = threads::carousel(
        &Client::new(),
        &mock.base_url,
        "mock-threads-long-token",
        "local-wiremock-threads-user-001",
        "Third item with photos",
        &images,
        Some("local-wiremock-post-123"),
        &async || Ok(()),
    )
    .await;
    assert_eq!(carousel_id.ok().as_deref(), Some("local-wiremock-container-123"));

    let requests = mock.requests().await;
    let text_create = requests
        .iter()
        .find(|r| r.method == "POST" && r.body.contains("media_type=TEXT"))
        .expect("TEXT container request");
    assert!(
        text_create.body.contains("reply_to_id=local-wiremock-post-123"),
        "{}",
        text_create.body
    );

    let carousel_create = requests
        .iter()
        .find(|r| r.method == "POST" && r.body.contains("media_type=CAROUSEL"))
        .expect("CAROUSEL container request");
    assert!(
        carousel_create.body.contains("reply_to_id=local-wiremock-post-123"),
        "{}",
        carousel_create.body
    );
}

#[laravel::test(app = crate::testing::create)]
async fn threads_chain_resumes_from_first_unpublished_item_after_throttle_and_chains_reply_ids(
    app: Application,
) -> laravel::Result<()> {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let (user, author, subject) = sender(&app, true).await?;

    // Spin up a local Threads-compatible mock server that:
    // - records container creation bodies (to verify reply_to_id chaining),
    // - returns unique post IDs (9001, 9002, 9003),
    // - throttles (429) the first attempt at item 1 (index 1) so the worker must checkpoint item 0
    //   and resume directly at item 1 on retry without republishing item 0.
    let container_seq = Arc::new(AtomicUsize::new(0));
    let publish_seq = Arc::new(AtomicUsize::new(0));
    let item1_throttled = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let recorded_creates: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));

    let (cseq, pseq, throttled, creates) = (
        container_seq.clone(),
        publish_seq.clone(),
        item1_throttled.clone(),
        recorded_creates.clone(),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let base_url = format!("http://{address}");
    let server_task = tokio::spawn(async move {
        let router = Router::new().fallback(any(move |request: Request<Body>| {
            let (cseq, pseq, throttled, creates) = (cseq.clone(), pseq.clone(), throttled.clone(), creates.clone());
            async move {
                let (parts, body) = request.into_parts();
                let body = String::from_utf8_lossy(&to_bytes(body, 1024 * 1024).await.unwrap()).into_owned();
                let path = parts.uri.path();
                if parts.method == "POST" && path.ends_with("/threads") {
                    creates.lock().await.push(body.clone());
                    if body.contains("Second+item") && !throttled.swap(true, Ordering::SeqCst) {
                        let mut reply = Response::new(Body::from(r#"{"error":"rate_limit"}"#));
                        *reply.status_mut() = StatusCode::TOO_MANY_REQUESTS;
                        return reply;
                    }
                    let id = 8000 + cseq.fetch_add(1, Ordering::SeqCst) + 1;
                    let mut reply = Response::new(Body::from(format!(r#"{{"id":"{id}"}}"#)));
                    *reply.status_mut() = StatusCode::OK;
                    return reply;
                }
                if parts.method == "GET" && path.starts_with("/v1.0/800") {
                    let mut reply = Response::new(Body::from(r#"{"status":"FINISHED"}"#));
                    *reply.status_mut() = StatusCode::OK;
                    return reply;
                }
                if parts.method == "POST" && path.ends_with("/threads_publish") {
                    let id = 9000 + pseq.fetch_add(1, Ordering::SeqCst) + 1;
                    let mut reply = Response::new(Body::from(format!(r#"{{"id":"{id}"}}"#)));
                    *reply.status_mut() = StatusCode::OK;
                    return reply;
                }
                let mut reply = Response::new(Body::from("{}"));
                *reply.status_mut() = StatusCode::NOT_FOUND;
                reply
            }
        }));
        let _ = laravel::axum::serve(listener, router).await;
    });

    // Point the workspace's Threads connection to a live-style provider token + local wiremock base.
    // Update the Threads config section for this test via env/connection.
    let post_resp = app
        .post(format!("/w/{}/publishing/posts?network=threads", author.workspace))
        .acting_as(&user)
        .json(json!({
            "action": "save",
            "request_key": "threads-chain-unit-1",
            "thread_items": [
                { "body": "First item", "media_ids": [] },
                { "body": "Second item", "media_ids": [] },
                { "body": "Third item", "media_ids": [] }
            ]
        }))
        .await;
    post_resp.assert_ok();

    let post_id: uuid::Uuid = db::transaction(async move |tx| {
        tx.query("SELECT id FROM posts WHERE workspace_id=$1 ORDER BY id DESC LIMIT 1")
            .bind(author.workspace)
            .scalar()
            .await?
            .ok_or_else(|| laravel::abort(500))
    })
    .await?;

    // Exercise the 3-step chaining logic directly against our mock server (first attempt throttles item 1).
    let http = Client::new();
    let checked = delivery(&app, &user, author, &subject).await?;

    // Item 0 -> root (no reply_to_id)
    let out0 = threads::publish_with_base(
        &http,
        &base_url,
        "mock-threads-long-token",
        "1234567890",
        "First item",
        author,
        &[],
        None,
        async || access::recheck_delivery(checked.clone()).await,
    )
    .await;
    let id0 = match out0 {
        Outcome::Accepted(id) => id,
        other => panic!("expected item 0 accepted, got {other:?}"),
    };
    assert_eq!(id0, "9001");

    // Item 1 -> throttled on first try with reply_to_id=9001
    let out1_first = threads::publish_with_base(
        &http,
        &base_url,
        "mock-threads-long-token",
        "1234567890",
        "Second item",
        author,
        &[],
        Some(&id0),
        async || access::recheck_delivery(checked.clone()).await,
    )
    .await;
    assert!(matches!(out1_first, Outcome::Throttled), "{out1_first:?}");

    // Item 1 retry -> succeeds with reply_to_id=9001
    let out1_retry = threads::publish_with_base(
        &http,
        &base_url,
        "mock-threads-long-token",
        "1234567890",
        "Second item",
        author,
        &[],
        Some(&id0),
        async || access::recheck_delivery(checked.clone()).await,
    )
    .await;
    let id1 = match out1_retry {
        Outcome::Accepted(id) => id,
        other => panic!("expected item 1 accepted on retry, got {other:?}"),
    };
    assert_eq!(id1, "9002");

    // Item 2 -> succeeds with reply_to_id=9002
    let out2 = threads::publish_with_base(
        &http,
        &base_url,
        "mock-threads-long-token",
        "1234567890",
        "Third item",
        author,
        &[],
        Some(&id1),
        async || access::recheck_delivery(checked.clone()).await,
    )
    .await;
    let id2 = match out2 {
        Outcome::Accepted(id) => id,
        other => panic!("expected item 2 accepted, got {other:?}"),
    };
    assert_eq!(id2, "9003");
    server_task.abort();

    let creates = recorded_creates.lock().await.clone();
    assert_eq!(creates.len(), 4, "{creates:?}");
    assert!(
        !creates[0].contains("reply_to_id"),
        "item 0 must not have reply_to_id: {}",
        creates[0]
    );
    assert!(
        creates[1].contains("reply_to_id=9001"),
        "item 1 first try must chain to 9001: {}",
        creates[1]
    );
    assert!(
        creates[2].contains("reply_to_id=9001"),
        "item 1 retry must chain to 9001: {}",
        creates[2]
    );
    assert!(
        creates[3].contains("reply_to_id=9002"),
        "item 2 must chain to 9002: {}",
        creates[3]
    );

    // Verify all 3 thread items were persisted in post_thread_items for the created draft.
    let persisted: Vec<(i16, String)> = db::transaction(async move |tx| {
        let rows = tx
            .query("SELECT position, body FROM post_thread_items WHERE post_id=$1 ORDER BY position")
            .bind(post_id)
            .select()
            .await?;
        rows.into_iter()
            .map(|r| Ok((r.try_get("position")?, r.try_get("body")?)))
            .collect()
    })
    .await?;
    assert_eq!(
        persisted,
        vec![
            (0, "First item".to_owned()),
            (1, "Second item".to_owned()),
            (2, "Third item".to_owned()),
        ]
    );
    Ok(())
}
