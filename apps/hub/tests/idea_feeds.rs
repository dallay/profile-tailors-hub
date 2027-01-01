//! Feeds in the content garden (`docs/architecture/ideas-content-garden.md`): RSS and Atom sources a
//! workspace follows, read safely from the open web, refreshed with back-off, kept to their newest
//! articles.

mod support;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use app::models::User;
use laravel::{
    axum::{
        Router,
        extract::{Path, State},
        http::{HeaderMap, StatusCode, header},
        routing::get,
    },
    db::{self, values},
    testing::prelude::*,
};
use serde_json::{Value, json};
use support::create_workspace;

/// The fixtures below are served on loopback, the one non-public address tests may trust.
fn feeds_app() -> Application {
    app::testing::configure()
        .with_env("IDEA_FEEDS_TRUSTED_HOST", "127.0.0.1")
        .create()
}

struct Team {
    workspace: uuid::Uuid,
    owner: User,
    member: User,
    other: User,
}

async fn team(app: &Application, name: &str) -> laravel::Result<Team> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let other = User::factory().create().await?;
    let workspace = create_workspace(app, &owner, name).await?;
    for user in [&member, &other] {
        db::table("workspace_memberships")
            .insert(values! { workspace_id: workspace, user_id: user.id, role: "member" })
            .await?;
    }
    Ok(Team {
        workspace,
        owner,
        member,
        other,
    })
}

fn feeds(workspace: uuid::Uuid) -> String {
    format!("/w/{workspace}/ideas/feeds")
}

/// How often each path was asked for, and the `If-None-Match` each of its requests carried.
#[derive(Clone, Default)]
struct Seen {
    hits: Arc<Mutex<HashMap<String, usize>>>,
    validators: Arc<Mutex<HashMap<String, Vec<Option<String>>>>>,
}

impl Seen {
    fn hits(&self, path: &str) -> usize {
        self.hits.lock().unwrap().get(path).copied().unwrap_or_default()
    }
}

fn rss(items: impl IntoIterator<Item = (String, String, i64)>) -> String {
    let items: String = items
        .into_iter()
        .map(|(guid, title, minute)| {
            let date = jiff::Timestamp::from_second(1_700_000_000 + minute * 60).unwrap();
            format!(
                "<item><title>{title}</title><link>https://news.example.com/{guid}</link><guid>{guid}</guid>\
                 <pubDate>{}</pubDate><description>About {title}</description></item>",
                date.strftime("%a, %d %b %Y %H:%M:%S GMT")
            )
        })
        .collect();
    format!(
        "<?xml version=\"1.0\"?><rss version=\"2.0\"><channel><title>Fixture News</title>\
         <link>https://news.example.com/</link>{items}</channel></rss>"
    )
}

fn item(guid: &str, title: &str, minute: i64) -> (String, String, i64) {
    (guid.to_owned(), title.to_owned(), minute)
}

/// A stand-in for the web: feeds, a page that links one, failures, and feeds that change.
async fn web() -> (String, Seen) {
    let seen = Seen::default();
    let router = Router::new()
        .route(
            "/{name}",
            get(
                async |State(seen): State<Seen>, Path(name): Path<String>, headers: HeaderMap| {
                    let hit = {
                        let mut hits = seen.hits.lock().unwrap();
                        let count = hits.entry(name.clone()).or_default();
                        *count += 1;
                        *count
                    };
                    let etag = headers
                        .get(header::IF_NONE_MATCH)
                        .and_then(|value| value.to_str().ok())
                        .map(str::to_owned);
                    seen.validators
                        .lock()
                        .unwrap()
                        .entry(name.clone())
                        .or_default()
                        .push(etag.clone());
                    let feed = |body: String| (StatusCode::OK, [(header::CONTENT_TYPE, "application/rss+xml")], body);
                    match (name.as_str(), hit) {
                        ("rss", _) if etag.as_deref() == Some("\"v1\"") => {
                            (StatusCode::NOT_MODIFIED, [(header::ETAG, "\"v1\"")], String::new())
                        }
                        ("rss", _) => (
                            StatusCode::OK,
                            [(header::ETAG, "\"v1\"")],
                            rss([item("a", "Alpha", 1), item("b", "Beta", 2)]),
                        ),
                        ("page", _) => (
                            StatusCode::OK,
                            [(header::CONTENT_TYPE, "text/html")],
                            "<html><head><link rel=\"alternate\" type=\"application/rss+xml\" href=\"/rss\"></head></html>"
                                .to_owned(),
                        ),
                        ("broken", _) => (StatusCode::INTERNAL_SERVER_ERROR, [(header::CONTENT_TYPE, "text/plain")], String::new()),
                        ("text", _) => (StatusCode::OK, [(header::CONTENT_TYPE, "text/plain")], "hello".to_owned()),
                        ("changing", 1) => feed(rss([item("a", "Alpha", 1), item("b", "Beta", 2)])),
                        ("changing", _) => feed(rss([
                            item("a", "Alpha revised", 1),
                            item("b", "Beta", 2),
                            item("c", "Gamma", 3),
                        ])),
                        ("flaky", 2) => (StatusCode::INTERNAL_SERVER_ERROR, [(header::CONTENT_TYPE, "text/plain")], String::new()),
                        ("flaky", _) => feed(rss([item("a", "Alpha", 1)])),
                        ("many", 1) => feed(rss((0..200).map(|n| item(&format!("m{n}"), &format!("Item {n}"), n)))),
                        ("many", _) => feed(rss((100..300).map(|n| item(&format!("m{n}"), &format!("Item {n}"), n)))),
                        _ => (StatusCode::NOT_FOUND, [(header::CONTENT_TYPE, "text/plain")], String::new()),
                    }
                },
            ),
        )
        .route(
            "/images/{name}",
            get(async |Path(name): Path<String>| match name.as_str() {
                "photo.png" => ([(header::CONTENT_TYPE, "image/png")], png()),
                _ => ([(header::CONTENT_TYPE, "text/plain")], b"not an image".to_vec()),
            }),
        )
        .with_state(seen.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        let _ = laravel::axum::serve(listener, router).await;
    });
    (base, seen)
}

fn png() -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(4, 3)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

async fn page(app: &Application, user: &User, workspace: uuid::Uuid, query: &str) -> Value {
    app.get(format!("{}{query}", feeds(workspace)))
        .acting_as(user)
        .await
        .assert_header("cache-control", "private, no-store")
        .assert_inertia()
        .prop("reading")
        .expect("reading")
        .clone()
}

fn titles(reading: &Value) -> Vec<String> {
    reading["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|item| item["title"].as_str().expect("title").to_owned())
        .collect()
}

async fn follow(app: &Application, user: &User, workspace: uuid::Uuid, url: &str) -> uuid::Uuid {
    let response = app
        .post(feeds(workspace))
        .acting_as(user)
        .json(json!({ "url": url }))
        .await;
    response.assert_ok();
    let body: Value = response.json();
    uuid::Uuid::parse_str(body["id"].as_str().expect("id")).expect("uuid")
}

async fn feed_row(id: uuid::Uuid) -> laravel::Result<(i32, Option<String>, i64)> {
    db::transaction(async move |tx| {
        let row = tx
            .query("SELECT failures,error,next_fetch_at FROM idea_feeds WHERE id=$1")
            .bind(id)
            .select_one()
            .await?
            .expect("feed");
        Ok((
            row.try_get("failures")?,
            row.try_get("error")?,
            row.try_get("next_fetch_at")?,
        ))
    })
    .await
}

/// A number the query reads for `id`; zero when there is none.
async fn number(sql: &'static str, id: uuid::Uuid) -> laravel::Result<i64> {
    db::transaction(async move |tx| {
        tx.query(sql)
            .bind(id)
            .scalar::<i64>()
            .await
            .map(Option::unwrap_or_default)
    })
    .await
}

async fn item_count(feed: uuid::Uuid) -> laravel::Result<i64> {
    number("SELECT count(*) FROM idea_feed_items WHERE feed_id=$1", feed).await
}

#[laravel::test(app = feeds_app)]
async fn following_a_page_finds_its_feed_and_lists_the_articles_newest_first(app: Application) -> laravel::Result<()> {
    let (web, _) = web().await;
    let team = team(&app, "Feeds follow").await?;
    let feed = follow(&app, &team.member, team.workspace, &format!("{web}/page")).await;

    let reading = page(&app, &team.member, team.workspace, "").await;
    assert_eq!(reading["feeds"][0]["title"], "Fixture News");
    assert_eq!(reading["feeds"][0]["url"], format!("{web}/rss"));
    assert_eq!(reading["feeds"][0]["canDelete"], true);
    assert_eq!(titles(&reading), ["Beta", "Alpha"]);
    assert_eq!(reading["items"][0]["feedTitle"], "Fixture News");
    assert_eq!(reading["items"][0]["url"], "https://news.example.com/b");
    assert!(reading["refreshedAt"].is_i64());

    // The feed itself, typed again, is already followed.
    app.post(feeds(team.workspace))
        .acting_as(&team.owner)
        .json(json!({ "url": format!("{web}/rss") }))
        .await
        .assert_invalid(&["url"]);

    let second = follow(&app, &team.member, team.workspace, &format!("{web}/changing")).await;
    let filtered = page(&app, &team.member, team.workspace, &format!("?feed={second}")).await;
    assert_eq!(filtered["selected"], second.to_string());
    assert_eq!(filtered["items"].as_array().unwrap().len(), 2);
    // Another workspace's feed, or nonsense, shows every feed.
    let other = page(
        &app,
        &team.member,
        team.workspace,
        &format!("?feed={}", uuid::Uuid::from_u128(42)),
    )
    .await;
    assert!(other["selected"].is_null());
    assert_eq!(other["items"].as_array().unwrap().len(), 4);
    assert_eq!(item_count(feed).await?, 2);
    Ok(())
}

#[laravel::test(app = feeds_app)]
async fn private_addresses_errors_and_non_feeds_are_refused(app: Application) -> laravel::Result<()> {
    let (web, seen) = web().await;
    let team = team(&app, "Feeds refused").await?;
    for url in [
        "http://10.0.0.1/rss".to_owned(),
        "http://169.254.169.254/latest/meta-data/".to_owned(),
        "http://[::1]/rss".to_owned(),
        "http://localhost/rss".to_owned(),
        "ftp://example.com/rss".to_owned(),
        "  ".to_owned(),
        format!("{web}/broken"),
        format!("{web}/text"),
        format!("{web}/missing"),
    ] {
        app.post(feeds(team.workspace))
            .acting_as(&team.member)
            .json(json!({ "url": url }))
            .await
            .assert_invalid(&["url"]);
    }
    // Each refusal says what went wrong, so the person knows what to try.
    for (url, says) in [
        (format!("{web}/missing"), "no feed at that address any more"),
        (format!("{web}/broken"), "having problems"),
        ("http://no-such-host.invalid/rss".to_owned(), "domain does not exist"),
    ] {
        let response = app
            .post(feeds(team.workspace))
            .acting_as(&team.member)
            .json(json!({ "url": url }))
            .await;
        response.assert_invalid(&["url"]);
        let message = response.json()["errors"]["url"][0]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert!(message.contains(says), "{url}: {message}");
    }
    app.assert_database_count("idea_feeds", 0).await;
    assert_eq!(seen.hits("rss"), 0, "a refused address is never requested");
    Ok(())
}

#[laravel::test(app = feeds_app)]
async fn a_refresh_saves_each_article_once_and_an_unchanged_feed_answers_not_modified(
    app: Application,
) -> laravel::Result<()> {
    let (web, seen) = web().await;
    let team = team(&app, "Feeds refresh").await?;
    let changing = follow(&app, &team.member, team.workspace, &format!("{web}/changing")).await;
    let unchanged = follow(&app, &team.member, team.workspace, &format!("{web}/rss")).await;
    let refresh = format!("{}/refreshes", feeds(team.workspace));

    // Read a moment ago: the button skips them.
    let response = app.post(&refresh).acting_as(&team.member).await;
    response.assert_ok();
    assert_eq!(response.json()["refreshed"], 0);
    assert_eq!(seen.hits("changing"), 1);

    app.travel(2.minutes());
    let response = app.post(&refresh).acting_as(&team.other).await;
    response.assert_ok();
    assert_eq!(response.json()["refreshed"], 2);
    assert_eq!(item_count(changing).await?, 3, "one new article, none twice");
    let reading = page(&app, &team.member, team.workspace, &format!("?feed={changing}")).await;
    assert_eq!(titles(&reading), ["Gamma", "Beta", "Alpha revised"]);
    assert_eq!(item_count(unchanged).await?, 2);
    assert_eq!(
        // Both feeds are read at once, so only the unchanged feed's own requests show its validator.
        seen.validators.lock().unwrap()["rss"]
            .last()
            .cloned()
            .flatten()
            .as_deref(),
        Some("\"v1\"")
    );
    Ok(())
}

#[laravel::test(app = feeds_app)]
async fn a_failing_feed_waits_longer_and_recovers(app: Application) -> laravel::Result<()> {
    let (web, seen) = web().await;
    let team = team(&app, "Feeds back-off").await?;
    let feed = follow(&app, &team.member, team.workspace, &format!("{web}/flaky")).await;

    // Not due yet: the worker leaves it alone.
    app.command("ideas:refresh-feeds").await.assert_successful();
    assert_eq!(seen.hits("flaky"), 1);

    app.travel(31.minutes());
    app.command("ideas:refresh-feeds").await.assert_successful();
    let (failures, error, next) = feed_row(feed).await?;
    assert_eq!((failures, error.as_deref()), (1, Some("status")));
    let now = laravel::now().timestamp().as_second();
    assert_eq!(next - now, 60 * 60, "the first failure waits an hour");
    let reading = page(&app, &team.member, team.workspace, "").await;
    assert_eq!(reading["feeds"][0]["error"], "status");

    app.command("ideas:refresh-feeds").await.assert_successful();
    assert_eq!(seen.hits("flaky"), 2, "a failing feed waits its turn");

    app.travel(61.minutes());
    app.command("ideas:refresh-feeds").await.assert_successful();
    let (failures, error, _) = feed_row(feed).await?;
    assert_eq!((failures, error), (0, None));
    Ok(())
}

#[laravel::test(app = feeds_app)]
async fn a_feed_keeps_its_newest_two_hundred_articles(app: Application) -> laravel::Result<()> {
    let (web, _) = web().await;
    let team = team(&app, "Feeds retention").await?;
    let feed = follow(&app, &team.member, team.workspace, &format!("{web}/many")).await;
    assert_eq!(item_count(feed).await?, 200);

    app.travel(31.minutes());
    app.command("ideas:refresh-feeds").await.assert_successful();
    assert_eq!(item_count(feed).await?, 200);
    let oldest = number("SELECT min(published_at) FROM idea_feed_items WHERE feed_id=$1", feed).await?;
    assert_eq!(oldest, 1_700_000_000 + 100 * 60, "the hundred oldest went");
    Ok(())
}

#[laravel::test(app = feeds_app)]
async fn only_its_follower_or_an_owner_stops_following_and_strangers_see_nothing(
    app: Application,
) -> laravel::Result<()> {
    let (web, _) = web().await;
    let team = team(&app, "Feeds access").await?;
    let feed = follow(&app, &team.member, team.workspace, &format!("{web}/rss")).await;
    let delete = format!("{}/{feed}/delete", feeds(team.workspace));

    let reading = page(&app, &team.other, team.workspace, "").await;
    assert_eq!(reading["feeds"][0]["canDelete"], false);
    app.post(&delete).acting_as(&team.other).await.assert_forbidden();

    let stranger = User::factory().create().await?;
    app.get(feeds(team.workspace))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.post(feeds(team.workspace))
        .acting_as(&stranger)
        .json(json!({ "url": format!("{web}/rss") }))
        .await
        .assert_not_found();
    app.post(&delete).acting_as(&stranger).await.assert_not_found();
    let elsewhere = create_workspace(&app, &stranger, "Elsewhere").await?;
    app.post(format!("{}/{feed}/delete", feeds(elsewhere)))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    app.post(&delete).acting_as(&team.owner).await.assert_ok();
    app.assert_database_count("idea_feeds", 0).await;
    app.assert_database_count("idea_feed_items", 0).await;
    Ok(())
}

#[laravel::test(app = feeds_app)]
async fn a_workspace_follows_up_to_fifty_feeds(app: Application) -> laravel::Result<()> {
    let (web, seen) = web().await;
    let team = team(&app, "Feeds limit").await?;
    for n in 0..50 {
        db::table("idea_feeds")
            .insert(values! {
                workspace_id: team.workspace, created_by: team.owner.id, url: format!("https://feeds.example.com/{n}"),
                title: format!("Feed {n}"), next_fetch_at: 4_000_000_000_i64, created_at: 1_i64,
            })
            .await?;
    }
    app.post(feeds(team.workspace))
        .acting_as(&team.member)
        .json(json!({ "url": format!("{web}/rss") }))
        .await
        .assert_invalid(&["url"]);
    assert_eq!(seen.hits("rss"), 0, "the limit is checked before reading");
    Ok(())
}

#[laravel::test(app = feeds_app)]
async fn an_article_saved_as_an_idea_keeps_its_link(app: Application) -> laravel::Result<()> {
    let (web, _) = web().await;
    let team = team(&app, "Feeds to ideas").await?;
    follow(&app, &team.member, team.workspace, &format!("{web}/rss")).await;
    let reading = page(&app, &team.member, team.workspace, "").await;
    let article = &reading["items"][0];
    app.post(format!("/w/{}/ideas", team.workspace))
        .acting_as(&team.member)
        .json(json!({ "title": article["title"], "body": article["summary"], "source_url": article["url"] }))
        .await
        .assert_ok();
    let workspace = team.workspace;
    let source = db::transaction(async move |tx| {
        tx.query("SELECT source_url FROM ideas WHERE workspace_id=$1")
            .bind(workspace)
            .scalar::<String>()
            .await
    })
    .await?;
    assert_eq!(source.as_deref(), Some("https://news.example.com/b"));
    Ok(())
}

/// Gives the feed's newest article an image at `url`, as a feed that links one would.
async fn picture(feed: uuid::Uuid, url: &str) -> laravel::Result<uuid::Uuid> {
    let url = url.to_owned();
    db::transaction(async move |tx| {
        tx.query(
            "UPDATE idea_feed_items SET image_url=$2 WHERE id=(
                SELECT id FROM idea_feed_items WHERE feed_id=$1 ORDER BY published_at DESC LIMIT 1) RETURNING id",
        )
        .bind(feed)
        .bind(url)
        .scalar::<uuid::Uuid>()
        .await
        .map(|id| id.expect("an article"))
    })
    .await
}

#[laravel::test(app = feeds_app)]
async fn an_article_image_is_copied_once_into_the_shared_library(app: Application) -> laravel::Result<()> {
    let (web, _) = web().await;
    let team = team(&app, "Feeds images").await?;
    let feed = follow(&app, &team.member, team.workspace, &format!("{web}/rss")).await;
    let item = picture(feed, &format!("{web}/images/photo.png")).await?;
    let path = format!("{}/items/{item}/image", feeds(team.workspace));

    let first = app.post(&path).acting_as(&team.member).await;
    first.assert_ok();
    let id = first.json()["id"].as_str().expect("id").to_owned();
    let again = app.post(&path).acting_as(&team.member).await;
    again.assert_ok();
    assert_eq!(
        again.json()["id"],
        id.as_str(),
        "the same bytes answer the file already there"
    );
    app.assert_database_count("media_files", 1).await;
    let visibility = db::table("media_files")
        .filter(db::col("id").eq(uuid::Uuid::parse_str(&id).unwrap()))
        .value::<String>("visibility")
        .await?;
    assert_eq!(visibility.as_deref(), Some("workspace"));

    // The image goes on an idea like one picked from the library.
    app.post(format!("/w/{}/ideas", team.workspace))
        .acting_as(&team.member)
        .json(json!({ "title": "From the feed", "media_ids": [id] }))
        .await
        .assert_ok();

    let stranger = User::factory().create().await?;
    app.post(&path).acting_as(&stranger).await.assert_not_found();
    let elsewhere = create_workspace(&app, &stranger, "Elsewhere").await?;
    app.post(format!("{}/items/{item}/image", feeds(elsewhere)))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test(app = feeds_app)]
async fn an_article_image_must_be_a_public_picture(app: Application) -> laravel::Result<()> {
    let (web, _) = web().await;
    let team = team(&app, "Feeds bad images").await?;
    let feed = follow(&app, &team.member, team.workspace, &format!("{web}/rss")).await;
    for (url, status) in [
        ("http://169.254.169.254/latest/meta-data/".to_owned(), 422),
        ("http://10.0.0.1/photo.png".to_owned(), 422),
        (format!("{web}/images/notes.txt"), 422),
        (format!("{web}/images/missing.png"), 422),
    ] {
        let item = picture(feed, &url).await?;
        app.post(format!("{}/items/{item}/image", feeds(team.workspace)))
            .acting_as(&team.member)
            .json(json!({}))
            .await
            .assert_status(status);
    }
    // An article without an image has nothing to copy.
    let bare = db::transaction(async move |tx| {
        tx.query("SELECT id FROM idea_feed_items WHERE feed_id=$1 AND image_url IS NULL LIMIT 1")
            .bind(feed)
            .scalar::<uuid::Uuid>()
            .await
    })
    .await?
    .expect("an article without an image");
    app.post(format!("{}/items/{bare}/image", feeds(team.workspace)))
        .acting_as(&team.member)
        .await
        .assert_not_found();
    app.assert_database_count("media_files", 0).await;
    Ok(())
}
