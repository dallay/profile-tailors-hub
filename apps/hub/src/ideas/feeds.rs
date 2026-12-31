//! Feeds a workspace follows and the articles read from them. Feeds are the workspace's, like groups
//! and tags: any member follows one, its follower or an owner stops following it.
//!
//! Network reads never happen inside a transaction. A refresh first claims its feeds by moving their
//! next turn forward, so a crashed or slow worker does not hold rows, and a second worker skips them.

use std::time::Duration;

use super::{
    access::{self, Access, Action},
    fetch::{Failure, Fetched, Fetcher, Validators},
    syndication::{self, Parsed},
};
use crate::workspaces::access::Lock;
use futures_util::future::join_all;
use laravel::{
    db::{self, FromRow, Transaction},
    validation::invalid,
};
use serde::Serialize;
use url::Url;

/// How many feeds one workspace follows.
const MAX_FEEDS: i64 = 50;
/// How many articles the page carries.
const PAGE_ITEMS: i64 = 100;
/// A feed that answered is read again after this long.
const REFRESH_EVERY: i64 = 30 * 60;
/// A failing feed waits twice as long after each failure, up to a day.
const MAX_BACKOFF: i64 = 24 * 60 * 60;
/// A feed read this recently is skipped by the refresh button.
const MANUAL_THROTTLE: i64 = 60;
/// How many due feeds one worker run claims, and how many it reads at once.
const WORKER_BATCH: i64 = 20;
const AT_ONCE: usize = 10;
/// How long a claim lasts before another worker may take the feed again.
const LEASE: i64 = 10 * 60;
/// One feed never takes longer than this, resolving its host included.
const FEED_DEADLINE: Duration = Duration::from_secs(15);

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct NewFeed {
    #[validate(max_length(2048))]
    url: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Page {
    feeds: Vec<Feed>,
    items: Vec<ItemRow>,
    /// The feed the articles are filtered to, when it is one of the workspace's.
    selected: Option<uuid::Uuid>,
    /// When a feed was last read, the newest of them.
    refreshed_at: Option<i64>,
}

#[derive(Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
struct FeedRow {
    id: uuid::Uuid,
    title: String,
    url: String,
    site_url: Option<String>,
    fetched_at: Option<i64>,
    error: Option<String>,
    #[serde(skip)]
    created_by: Option<uuid::Uuid>,
}

/// A feed with what the reader may do to it; every request is decided again on the server.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Feed {
    #[serde(flatten)]
    feed: FeedRow,
    can_delete: bool,
}

#[derive(Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
struct ItemRow {
    id: uuid::Uuid,
    feed_id: uuid::Uuid,
    feed_title: String,
    title: String,
    url: Option<String>,
    summary: String,
    image_url: Option<String>,
    author: Option<String>,
    published_at: i64,
}

/// A feed claimed for a refresh.
#[derive(FromRow)]
struct Claimed {
    id: uuid::Uuid,
    url: String,
    etag: Option<String>,
    last_modified: Option<String>,
}

/// The workspace's feeds and their newest articles, all of them or one feed's.
pub(crate) async fn list(
    workspace: uuid::Uuid,
    actor: uuid::Uuid,
    selected: Option<uuid::Uuid>,
) -> laravel::Result<Page> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, workspace, actor, Lock::Shared).await?;
        let rows = tx
            .query(
                "SELECT id,title,url,site_url,fetched_at,error,created_by FROM idea_feeds
                  WHERE workspace_id=$1 ORDER BY lower(title), id",
            )
            .bind(workspace)
            .select_as::<FeedRow>()
            .await?;
        let selected = selected.filter(|id| rows.iter().any(|row| row.id == *id));
        // With no feed chosen the filter is the workspace itself.
        let items = tx
            .query(
                "SELECT i.id,i.feed_id,f.title AS feed_title,i.title,i.url,i.summary,i.image_url,i.author,i.published_at
                   FROM idea_feed_items i JOIN idea_feeds f ON f.id=i.feed_id
                  WHERE f.workspace_id=$1 AND (f.id=$2 OR $3)
                  ORDER BY i.published_at DESC, i.id DESC LIMIT $4",
            )
            .bind(workspace)
            .bind(selected.unwrap_or_default())
            .bind(selected.is_none())
            .bind(PAGE_ITEMS)
            .select_as::<ItemRow>()
            .await?;
        let refreshed_at = rows.iter().filter_map(|row| row.fetched_at).max();
        let feeds = rows
            .into_iter()
            .map(|feed| Feed {
                can_delete: access.allows(Action::DeleteBoardItem, Access::shared(feed.created_by)),
                feed,
            })
            .collect();
        Ok(Page {
            feeds,
            items,
            selected,
            refreshed_at,
        })
    })
    .await
}

/// Follows the feed at the address, or the feed a page at the address links to. It is read once
/// first, so an address that is not a reachable feed is refused with the reason.
pub(crate) async fn follow(workspace: uuid::Uuid, actor: uuid::Uuid, input: NewFeed) -> laravel::Result<uuid::Uuid> {
    let address = address(input.url)?;
    db::transaction(async move |tx| {
        let access = access::authorize(tx, workspace, actor, Lock::Shared).await?;
        access.row(Action::EditBoard, Access::shared(Some(actor)))?;
        room_for_one_more(tx, workspace).await
    })
    .await?;

    let now = crate::publishing::now();
    let (url, parsed, validators) = match first_read(Fetcher::from_config(), &address, now).await {
        Ok(read) => read,
        Err(failure) => refuse(failure)?,
    };

    db::transaction(async move |tx| {
        access::authorize(tx, workspace, actor, Lock::Exclusive).await?;
        room_for_one_more(tx, workspace).await?;
        let id = tx
            .query(
                "INSERT INTO idea_feeds(workspace_id,created_by,url,title,site_url,etag,last_modified,
                                        next_fetch_at,fetched_at,created_at)
                 VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$9)
                 ON CONFLICT (workspace_id,url) DO NOTHING RETURNING id",
            )
            .bind(workspace)
            .bind(actor)
            .bind(url.as_str())
            .bind(&parsed.title)
            .bind(parsed.site_url.as_deref())
            .bind(validators.etag.as_deref())
            .bind(validators.last_modified.as_deref())
            .bind(now + REFRESH_EVERY)
            .bind(now)
            .scalar::<uuid::Uuid>()
            .await?;
        let Some(id) = id else {
            invalid!(url => "This workspace already follows that feed.");
        };
        store_items(tx, id, &parsed).await?;
        Ok(id)
    })
    .await
}

/// The address as typed, with https assumed when it names no scheme.
fn address(raw: Option<String>) -> laravel::Result<Url> {
    let raw = raw.unwrap_or_default();
    let raw = raw.trim();
    if raw.is_empty() {
        invalid!(url => "Paste the address of a feed or a website.");
    }
    let with_scheme = if raw.contains("://") {
        raw.to_owned()
    } else {
        format!("https://{raw}")
    };
    match Url::parse(&with_scheme) {
        Ok(url) if matches!(url.scheme(), "http" | "https") && url.host().is_some() => Ok(url),
        _ => invalid!(url => "Use a web address that starts with http or https."),
    }
}

async fn room_for_one_more(tx: &mut Transaction<'_>, workspace: uuid::Uuid) -> laravel::Result<()> {
    let count = tx
        .query("SELECT count(*) FROM idea_feeds WHERE workspace_id=$1")
        .bind(workspace)
        .scalar::<i64>()
        .await?
        .unwrap_or_default();
    if count >= MAX_FEEDS {
        invalid!(url => "A workspace follows up to 50 feeds. Stop following one to add another.");
    }
    Ok(())
}

fn refuse<T>(failure: Failure) -> laravel::Result<T> {
    match failure {
        Failure::Blocked => invalid!(url => "That address is not on the public internet."),
        Failure::Unreachable => invalid!(url => "That site did not answer. Check the address and try again."),
        Failure::NoSuchHost => invalid!(url => "That domain does not exist. Check the address."),
        Failure::TimedOut => invalid!(url => "That site took too long to answer. Try again later."),
        Failure::Status(404 | 410) => invalid!(
            url => "There is no feed at that address any more. Paste the site's home page to look for its current feed."
        ),
        Failure::Status(401 | 403) => invalid!(url => "That site does not let feed readers in."),
        Failure::Status(429) => invalid!(url => "That site is limiting requests right now. Try again later."),
        Failure::Status(500..) => invalid!(url => "That site is having problems. Try again later."),
        Failure::Status(_) => invalid!(url => "That address answered with an error."),
        Failure::TooLarge => invalid!(url => "That feed is too large to read."),
        Failure::NotAFeed => invalid!(url => "There is no RSS or Atom feed at that address."),
    }
}

/// Reads a feed being followed: the address itself, or the feed its page links to.
async fn first_read(fetcher: Fetcher, address: &Url, now: i64) -> Result<(Url, Parsed, Validators), Failure> {
    let (url, content_type, bytes, validators) = body(fetcher, address).await?;
    if let Some(parsed) = syndication::parse(&bytes, &url, now) {
        return Ok((url, parsed, validators));
    }
    let looks_like_html = content_type.contains("html") || bytes.trim_ascii_start().starts_with(b"<!");
    let linked = looks_like_html
        .then(|| syndication::discover(&bytes, &url))
        .flatten()
        .ok_or(Failure::NotAFeed)?;
    let (url, _, bytes, validators) = body(fetcher, &linked).await?;
    let parsed = syndication::parse(&bytes, &url, now).ok_or(Failure::NotAFeed)?;
    Ok((url, parsed, validators))
}

async fn body(fetcher: Fetcher, url: &Url) -> Result<(Url, String, Vec<u8>, Validators), Failure> {
    let fetched = tokio::time::timeout(FEED_DEADLINE, fetcher.get(url, &Validators::default()))
        .await
        .map_err(|_| Failure::TimedOut)??;
    match fetched {
        Fetched::Body {
            url,
            content_type,
            bytes,
            validators,
        } => Ok((url, content_type, bytes, validators)),
        Fetched::NotModified => Err(Failure::Status(304)),
    }
}

/// Stops following a feed; its follower or an owner may.
pub(crate) async fn unfollow(workspace: uuid::Uuid, actor: uuid::Uuid, feed: uuid::Uuid) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, workspace, actor, Lock::Exclusive).await?;
        let row = tx
            .query("SELECT created_by FROM idea_feeds WHERE id=$1 AND workspace_id=$2 FOR UPDATE")
            .bind(feed)
            .bind(workspace)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        let author: Option<uuid::Uuid> = row.try_get("created_by")?;
        access.row(Action::DeleteBoardItem, Access::shared(author))?;
        tx.query("DELETE FROM idea_feeds WHERE id=$1")
            .bind(feed)
            .statement()
            .await?;
        Ok(())
    })
    .await
}

/// The media library's largest image.
const IMAGE_BYTES: u64 = 5 * 1024 * 1024;

/// Copies an article's image into the workspace's media library, shared like the idea it will go
/// on, and answers the library file. Saving the same image again answers the file already there.
pub(crate) async fn import_image(
    workspace: uuid::Uuid,
    actor: uuid::Uuid,
    item: uuid::Uuid,
) -> laravel::Result<uuid::Uuid> {
    let address = db::transaction(async move |tx| {
        access::authorize(tx, workspace, actor, Lock::Shared).await?;
        tx.query(
            "SELECT i.image_url FROM idea_feed_items i JOIN idea_feeds f ON f.id=i.feed_id
              WHERE i.id=$1 AND f.workspace_id=$2",
        )
        .bind(item)
        .bind(workspace)
        .scalar::<Option<String>>()
        .await
    })
    .await?
    .flatten()
    .ok_or_else(|| laravel::abort(404))?;
    let url = Url::parse(&address).map_err(|_| laravel::abort(404))?;
    let fetched = tokio::time::timeout(
        FEED_DEADLINE,
        Fetcher::from_config()
            .reading_up_to(IMAGE_BYTES)
            .get(&url, &Validators::default()),
    )
    .await;
    let Ok(Ok(Fetched::Body { url, bytes, .. })) = fetched else {
        invalid!(image => "The article's image could not be read.");
    };
    let name = url
        .path_segments()
        .and_then(|mut segments| segments.next_back())
        .filter(|segment| !segment.is_empty() && segment.len() <= 200 && !segment.contains('\\'))
        .unwrap_or("article-image")
        .to_owned();
    let author = crate::publishing::application::Author {
        workspace,
        user: actor,
        threads: false,
    };
    // The library checks that the bytes are a JPEG or PNG image it can read.
    Ok(crate::media::store(author, name, bytes, None).await?.id)
}

/// Reads again the workspace's feeds that were not read in the last minute; how many were read.
pub(crate) async fn refresh_workspace(workspace: uuid::Uuid, actor: uuid::Uuid) -> laravel::Result<usize> {
    let now = crate::publishing::now();
    let claimed = db::transaction(async move |tx| {
        access::authorize(tx, workspace, actor, Lock::Shared).await?;
        tx.query(
            "UPDATE idea_feeds SET next_fetch_at=$2 WHERE id IN (
                    SELECT id FROM idea_feeds WHERE workspace_id=$1 AND coalesce(fetched_at,0)<=$3
                     ORDER BY id FOR UPDATE SKIP LOCKED)
                 RETURNING id,url,etag,last_modified",
        )
        .bind(workspace)
        .bind(now + LEASE)
        .bind(now - MANUAL_THROTTLE)
        .select_as::<Claimed>()
        .await
    })
    .await?;
    refresh(claimed, now).await
}

/// Reads the feeds whose turn has come, a batch at a time; how many were read.
pub(crate) async fn refresh_due() -> laravel::Result<usize> {
    let now = crate::publishing::now();
    let claimed = db::transaction(async move |tx| {
        tx.query(
            "UPDATE idea_feeds SET next_fetch_at=$1+$2 WHERE id IN (
                    SELECT id FROM idea_feeds WHERE next_fetch_at<=$1
                     ORDER BY next_fetch_at LIMIT $3 FOR UPDATE SKIP LOCKED)
                 RETURNING id,url,etag,last_modified",
        )
        .bind(now)
        .bind(LEASE)
        .bind(WORKER_BATCH)
        .select_as::<Claimed>()
        .await
    })
    .await?;
    refresh(claimed, now).await
}

/// Reads claimed feeds, a few at a time, and records each answer on its own.
async fn refresh(claimed: Vec<Claimed>, now: i64) -> laravel::Result<usize> {
    let fetcher = Fetcher::from_config();
    let count = claimed.len();
    let mut claimed = claimed.into_iter().peekable();
    while claimed.peek().is_some() {
        let batch: Vec<Claimed> = claimed.by_ref().take(AT_ONCE).collect();
        let reads = join_all(batch.iter().map(|feed| reread(fetcher, feed, now))).await;
        for (feed, read) in batch.iter().zip(reads) {
            record(feed.id, read, now).await?;
        }
    }
    Ok(count)
}

/// A feed's new articles, `None` when it answered that nothing changed.
async fn reread(fetcher: Fetcher, feed: &Claimed, now: i64) -> Result<Option<(Parsed, Validators)>, Failure> {
    let url = Url::parse(&feed.url).map_err(|_| Failure::Blocked)?;
    let validators = Validators {
        etag: feed.etag.clone(),
        last_modified: feed.last_modified.clone(),
    };
    let fetched = tokio::time::timeout(FEED_DEADLINE, fetcher.get(&url, &validators))
        .await
        .map_err(|_| Failure::TimedOut)??;
    match fetched {
        Fetched::NotModified => Ok(None),
        Fetched::Body {
            url,
            bytes,
            validators: fresh,
            ..
        } => {
            let parsed = syndication::parse(&bytes, &url, now).ok_or(Failure::NotAFeed)?;
            Ok(Some((parsed, fresh)))
        }
    }
}

async fn record(
    feed: uuid::Uuid,
    read: Result<Option<(Parsed, Validators)>, Failure>,
    now: i64,
) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        let failures = tx
            .query("SELECT failures FROM idea_feeds WHERE id=$1 FOR UPDATE")
            .bind(feed)
            .scalar::<i32>()
            .await?;
        // Unfollowed while it was being read.
        let Some(failures) = failures else { return Ok(()) };
        match read {
            Ok(Some((parsed, validators))) => {
                tx.query(
                    "UPDATE idea_feeds SET title=$2,site_url=$3,etag=$4,last_modified=$5,fetched_at=$6,
                            next_fetch_at=$7,failures=0,error=NULL WHERE id=$1",
                )
                .bind(feed)
                .bind(&parsed.title)
                .bind(parsed.site_url.as_deref())
                .bind(validators.etag.as_deref())
                .bind(validators.last_modified.as_deref())
                .bind(now)
                .bind(now + REFRESH_EVERY)
                .statement()
                .await?;
                store_items(tx, feed, &parsed).await?;
            }
            Ok(None) => {
                tx.query("UPDATE idea_feeds SET fetched_at=$2,next_fetch_at=$3,failures=0,error=NULL WHERE id=$1")
                    .bind(feed)
                    .bind(now)
                    .bind(now + REFRESH_EVERY)
                    .statement()
                    .await?;
            }
            Err(failure) => {
                let failures = failures.saturating_add(1);
                tx.query("UPDATE idea_feeds SET failures=$2,error=$3,next_fetch_at=$4 WHERE id=$1")
                    .bind(feed)
                    .bind(failures)
                    .bind(failure.code())
                    .bind(now + backoff(failures))
                    .statement()
                    .await?;
            }
        }
        Ok(())
    })
    .await
}

/// How long a feed waits after its `failures`-th failure in a row: twice as long each time.
fn backoff(failures: i32) -> i64 {
    let doublings = failures.clamp(1, 6) as u32;
    (REFRESH_EVERY << doublings).min(MAX_BACKOFF)
}

/// Saves a document's articles once each, then keeps only the feed's newest ones.
async fn store_items(tx: &mut Transaction<'_>, feed: uuid::Uuid, parsed: &Parsed) -> laravel::Result<()> {
    if !parsed.items.is_empty() {
        let items = serde_json::to_string(&parsed.items).map_err(|_| laravel::abort(500))?;
        tx.query(
            "INSERT INTO idea_feed_items(feed_id,guid,title,url,summary,image_url,author,published_at)
             SELECT $1,i.guid,i.title,i.url,i.summary,i.image_url,i.author,i.published_at
               FROM jsonb_to_recordset($2::text::jsonb)
                 AS i(guid text,title text,url text,summary text,image_url text,author text,published_at bigint)
             ON CONFLICT (feed_id,guid) DO UPDATE SET title=EXCLUDED.title,url=EXCLUDED.url,
                summary=EXCLUDED.summary,image_url=EXCLUDED.image_url,author=EXCLUDED.author",
        )
        .bind(feed)
        .bind(items)
        .statement()
        .await?;
    }
    tx.query(
        "DELETE FROM idea_feed_items WHERE id IN (
            SELECT id FROM idea_feed_items WHERE feed_id=$1
             ORDER BY published_at DESC, id DESC OFFSET $2)",
    )
    .bind(feed)
    .bind(syndication::MAX_ITEMS as i64)
    .statement()
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failing_feed_waits_twice_as_long_each_time_up_to_a_day() {
        let waits: Vec<i64> = (1..=8).map(backoff).collect();
        assert_eq!(waits[0], 60 * 60);
        assert_eq!(waits[1], 2 * 60 * 60);
        assert!(waits.windows(2).all(|pair| pair[0] <= pair[1]));
        assert_eq!(*waits.last().unwrap(), MAX_BACKOFF);
    }

    #[test]
    fn an_address_without_a_scheme_is_read_as_https() {
        assert_eq!(
            address(Some(" news.example.com/rss ".to_owned())).unwrap().as_str(),
            "https://news.example.com/rss"
        );
        assert!(address(Some("ftp://example.com/feed".to_owned())).is_err());
        assert!(address(Some(String::new())).is_err());
    }
}
