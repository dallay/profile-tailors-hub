//! Searches Unsplash and copies a chosen photo into the workspace library, so it can be published
//! like any upload. The access key stays on the server. Following the API guidelines, an import
//! reports the download to Unsplash and keeps the photographer's credit with the file.
use super::Credit;
use crate::{
    config::services::Unsplash,
    publishing::{
        access::{self, Action},
        application::Author,
    },
};
use reqwest::{Client, redirect::Policy};
use serde::Serialize;
use serde_json::Value;
use url::Url;

const API: &str = "https://api.unsplash.com";
const IMAGES_HOST: &str = "images.unsplash.com";
const PER_PAGE: u32 = 24;
/// Longest side of an imported photo, under the library's pixel limit and well under its size limit.
const IMPORT_WIDTH: &str = "2048";
const REFERRAL: &str = "utm_source=profile_tailors&utm_medium=referral";

/// A search result, with what the picker shows and the credit it must display.
#[derive(Serialize, Debug, PartialEq)]
pub(crate) struct Photo {
    id: String,
    description: Option<String>,
    thumb: String,
    width: u64,
    height: u64,
    color: Option<String>,
    credit_name: String,
    credit_url: String,
}

struct Api {
    base: Url,
    key: String,
}

fn api() -> Option<Api> {
    let config = laravel::config();
    let settings = config.section::<Unsplash>();
    let key = settings.access_key.clone().filter(|key| !key.trim().is_empty())?;
    let base = settings
        .api_base_url
        .as_deref()
        .filter(|base| !base.trim().is_empty())
        .unwrap_or(API);
    let base = Url::parse(base).ok()?;
    let local = base.scheme() == "http" && matches!(base.host_str(), Some("127.0.0.1" | "localhost"));
    if !local && (base.scheme() != "https" || base.host_str() != Some("api.unsplash.com")) {
        return None;
    }
    Some(Api { base, key })
}

/// Whether the picker offers Unsplash: only with an access key.
pub(crate) fn enabled() -> bool {
    api().is_some()
}

fn client() -> laravel::Result<Client> {
    Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .redirect(Policy::none())
        .build()
        .map_err(|_| laravel::abort(503))
}

impl Api {
    async fn get(&self, http: &Client, path: &str, query: &[(&str, &str)]) -> laravel::Result<Value> {
        let mut url = self.base.join(path).map_err(|_| laravel::abort(502))?;
        url.query_pairs_mut().extend_pairs(query);
        let response = http
            .get(url)
            .header("authorization", format!("Client-ID {}", self.key))
            .header("accept-version", "v1")
            .send()
            .await
            .map_err(|_| laravel::abort(502))?;
        match response.status().as_u16() {
            200..=299 => response.json().await.map_err(|_| laravel::abort(502)),
            403 | 429 => Err(laravel::abort(429)),
            404 => Err(laravel::abort(404)),
            _ => Err(laravel::abort(502)),
        }
    }

    /// Photo bytes come only from Unsplash's image host, or the configured local mock in tests.
    fn image_url(&self, raw: &str) -> Option<Url> {
        let mut url = Url::parse(raw).ok()?;
        let unsplash = url.scheme() == "https" && url.host_str() == Some(IMAGES_HOST);
        let mock = self.base.scheme() == "http" && url.origin() == self.base.origin();
        if !unsplash && !mock {
            return None;
        }
        url.query_pairs_mut()
            .append_pair("w", IMPORT_WIDTH)
            .append_pair("fm", "jpg")
            .append_pair("q", "80");
        Some(url)
    }
}

fn credit_url(profile: &str) -> String {
    let separator = if profile.contains('?') { '&' } else { '?' };
    format!("{profile}{separator}{REFERRAL}")
}

fn photo(value: &Value) -> Option<Photo> {
    Some(Photo {
        id: value["id"].as_str()?.to_owned(),
        description: value["alt_description"]
            .as_str()
            .or(value["description"].as_str())
            .map(str::to_owned),
        thumb: value["urls"]["small"].as_str()?.to_owned(),
        width: value["width"].as_u64()?,
        height: value["height"].as_u64()?,
        color: value["color"].as_str().map(str::to_owned),
        credit_name: value["user"]["name"].as_str()?.to_owned(),
        credit_url: credit_url(value["user"]["links"]["html"].as_str()?),
    })
}

/// One page of results for `query`, or Unsplash's editorial feed when it is empty.
pub(crate) async fn search(author: Author, query: &str, page: u32) -> laravel::Result<Vec<Photo>> {
    search_with(&api().ok_or_else(|| laravel::abort(404))?, author, query, page).await
}

async fn search_with(api: &Api, author: Author, query: &str, page: u32) -> laravel::Result<Vec<Photo>> {
    // Only someone who may add to the library spends the workspace's Unsplash quota.
    laravel::db::transaction(async move |tx| access::authorize(tx, author, Action::UploadMedia).await.map(drop))
        .await?;
    let http = client()?;
    let page = page.clamp(1, 50).to_string();
    let per_page = PER_PAGE.to_string();
    let query = query.trim();
    let found = if query.is_empty() {
        api.get(&http, "photos", &[("page", &page), ("per_page", &per_page)])
            .await?
    } else {
        let results = api
            .get(
                &http,
                "search/photos",
                &[
                    ("query", query),
                    ("page", &page),
                    ("per_page", &per_page),
                    ("content_filter", "high"),
                ],
            )
            .await?;
        results["results"].clone()
    };
    Ok(found.as_array().into_iter().flatten().filter_map(photo).collect())
}

/// Copies photo `id` into `author`'s library and returns the new file.
pub(crate) async fn import(author: Author, id: &str) -> laravel::Result<uuid::Uuid> {
    import_with(&api().ok_or_else(|| laravel::abort(404))?, author, id).await
}

async fn import_with(api: &Api, author: Author, id: &str) -> laravel::Result<uuid::Uuid> {
    if id.is_empty()
        || id.len() > 64
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    {
        return Err(laravel::abort(422));
    }
    laravel::db::transaction(async move |tx| access::authorize(tx, author, Action::UploadMedia).await.map(drop))
        .await?;
    let http = client()?;
    let found = api.get(&http, &format!("photos/{id}"), &[]).await?;
    let photo = photo(&found).ok_or_else(|| laravel::abort(502))?;
    let source = found["urls"]["raw"]
        .as_str()
        .and_then(|raw| api.image_url(raw))
        .ok_or_else(|| laravel::abort(502))?;
    // Unsplash counts a download only through this endpoint, which its guidelines require.
    let tracking = found["links"]["download_location"]
        .as_str()
        .ok_or_else(|| laravel::abort(502))?;
    let tracking = Url::parse(tracking).map_err(|_| laravel::abort(502))?;
    if tracking.origin() != api.base.origin() {
        return Err(laravel::abort(502));
    }
    let query: Vec<(String, String)> = tracking.query_pairs().into_owned().collect();
    let query: Vec<(&str, &str)> = query
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();
    api.get(&http, tracking.path().trim_start_matches('/'), &query).await?;

    let response = http.get(source).send().await.map_err(|_| laravel::abort(502))?;
    if !response.status().is_success() {
        return Err(laravel::abort(502));
    }
    if response
        .content_length()
        .is_some_and(|length| length > super::MAX_BYTES)
    {
        return Err(laravel::abort(422));
    }
    let bytes = response.bytes().await.map_err(|_| laravel::abort(502))?.to_vec();
    let credit = Credit {
        provider: "unsplash",
        provider_id: photo.id.clone(),
        name: photo.credit_name,
        url: photo.credit_url,
    };
    Ok(
        super::store(author, format!("unsplash-{}.jpg", photo.id), bytes, Some(credit))
            .await?
            .id,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use laravel::{
        axum::{Router, extract::State, http::Uri, routing::get},
        db,
        testing::prelude::*,
    };
    use std::sync::{Arc, Mutex};

    type Seen = Arc<Mutex<Vec<String>>>;

    fn jpeg() -> Vec<u8> {
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(4, 3)
            .write_to(&mut bytes, image::ImageFormat::Jpeg)
            .unwrap();
        bytes.into_inner()
    }

    /// A stand-in for the Unsplash API and image host. `image_base` is where the photo's bytes
    /// claim to live.
    async fn mock(image_base: Option<&str>) -> (Api, Seen) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let images = image_base.unwrap_or(&base).to_owned();
        let photo = json!({
            "id": "abc-123", "width": 4000, "height": 3000, "color": "#aabbcc",
            "alt_description": "A quiet lake",
            "urls": {"small": format!("{images}/small.jpg"), "raw": format!("{images}/raw.jpg?ixid=1")},
            "user": {"name": "Ana Photographer", "links": {"html": "https://unsplash.com/@ana"}},
            "links": {"download_location": format!("{base}/photos/abc-123/download?ixid=1")}
        });
        let seen = Seen::default();
        let router = Router::new()
            .route(
                "/search/photos",
                get({
                    let photo = photo.clone();
                    async move || laravel::axum::Json(json!({"results": [photo]}))
                }),
            )
            .route("/photos/abc-123", get(async move || laravel::axum::Json(photo)))
            .route(
                "/photos/abc-123/download",
                get(async || laravel::axum::Json(json!({"url": "ok"}))),
            )
            .route("/raw.jpg", get(async || jpeg()))
            .layer(laravel::axum::middleware::from_fn_with_state(
                seen.clone(),
                async |State(seen): State<Seen>, uri: Uri, request, next: laravel::axum::middleware::Next| {
                    seen.lock().unwrap().push(uri.to_string());
                    next.run(request).await
                },
            ));
        tokio::spawn(async move {
            let _ = laravel::axum::serve(listener, router).await;
        });
        let api = Api {
            base: Url::parse(&base).unwrap(),
            key: "test-key".into(),
        };
        (api, seen)
    }

    async fn author(app: &Application) -> laravel::Result<Author> {
        let user = crate::models::User::factory().create().await?;
        app.post("/workspaces")
            .acting_as(&user)
            .json(json!({"name":"Stock"}))
            .await
            .assert_ok();
        let workspace = db::table("workspaces")
            .filter(db::col("name").eq("Stock"))
            .value::<uuid::Uuid>("id")
            .await?
            .unwrap();
        Ok(Author {
            workspace,
            user: user.id,
            threads: false,
        })
    }

    #[laravel::test(app = crate::testing::create)]
    async fn search_lists_photos_with_their_credit(app: Application) -> laravel::Result<()> {
        let author = author(&app).await?;
        let (api, seen) = mock(None).await;
        let photos = search_with(&api, author, "lake", 1).await?;
        assert_eq!(photos.len(), 1);
        assert_eq!(photos[0].credit_name, "Ana Photographer");
        assert_eq!(photos[0].credit_url, format!("https://unsplash.com/@ana?{REFERRAL}"));
        let seen = seen.lock().unwrap().clone();
        assert!(
            seen[0].starts_with("/search/photos?query=lake&page=1&per_page=24"),
            "{seen:?}"
        );
        Ok(())
    }

    #[laravel::test(app = crate::testing::create)]
    async fn an_import_reports_the_download_and_keeps_the_credit(app: Application) -> laravel::Result<()> {
        let author = author(&app).await?;
        let (api, seen) = mock(None).await;
        let id = import_with(&api, author, "abc-123").await?;
        app.assert_database_has(
            "media_files",
            json!({
                "id": id, "name": "unsplash-abc-123.jpg", "provider": "unsplash", "provider_id": "abc-123",
                "credit_name": "Ana Photographer", "credit_url": format!("https://unsplash.com/@ana?{REFERRAL}")
            }),
        )
        .await;
        let seen = seen.lock().unwrap().clone();
        assert!(seen.contains(&"/photos/abc-123/download?ixid=1".to_owned()), "{seen:?}");
        assert!(
            seen.iter().any(|uri| uri.starts_with("/raw.jpg?ixid=1&w=2048&fm=jpg")),
            "{seen:?}"
        );
        Ok(())
    }

    #[laravel::test(app = crate::testing::create)]
    async fn picking_a_photo_already_uploaded_by_hand_adds_its_credit(app: Application) -> laravel::Result<()> {
        let author = author(&app).await?;
        let (api, _) = mock(None).await;
        let uploaded = crate::media::upload(author, "lake.jpg".into(), jpeg()).await?;
        let imported = import_with(&api, author, "abc-123").await?;
        assert_eq!(imported, uploaded);
        app.assert_database_count("media_files", 1).await;
        app.assert_database_has(
            "media_files",
            json!({"id": uploaded, "name": "lake.jpg", "provider": "unsplash", "credit_name": "Ana Photographer"}),
        )
        .await;
        Ok(())
    }

    #[laravel::test(app = crate::testing::create)]
    async fn photo_bytes_come_only_from_the_unsplash_image_host(app: Application) -> laravel::Result<()> {
        let author = author(&app).await?;
        let (api, _) = mock(Some("http://169.254.169.254")).await;
        assert!(import_with(&api, author, "abc-123").await.is_err());
        assert!(import_with(&api, author, "../secrets").await.is_err());
        app.assert_database_count("media_files", 0).await;
        Ok(())
    }
}
