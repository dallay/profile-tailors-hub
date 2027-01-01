//! The bounded window of posts the Social page shows: one keyset page of a list, one page of the
//! queue, or one calendar window, plus the workspace's exact counts per list.
//!
//! Every query starts from an index range of one workspace and network, then looks up each row's
//! partner by primary key. The `OFFSET 0` fences keep the planner from turning that into a merge
//! join over a whole primary key, which reads every tenant's newer rows before the first match.

use super::{
    access::Access,
    application::{Entry, Listed, ListedThreadItem},
};
use laravel::db::{FromRow, Transaction};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

pub(crate) const PAGE_SIZE: usize = 50;
/// The widest window a month view may ask for: with its leading and trailing weeks it spans at
/// most 42 days, plus a day either side for any time zone.
const MAX_MONTH_WINDOW: i64 = 44 * 86_400;
/// The widest window a week view may ask for: 7 days plus a day either side. A week lists up to
/// [`WEEK_PER_DAY`] posts a day, so a month-wide week window would return thousands of bodies.
const MAX_WEEK_WINDOW: i64 = 9 * 86_400;
/// Posts shown per local day: a month cell lists three, a week column more before it says how
/// many it left out.
const MONTH_PER_DAY: i64 = 3;
const WEEK_PER_DAY: i64 = 50;
/// Undated drafts listed beside the calendar; the panel shows the exact total.
const UNDATED: i64 = 50;

/// What part of the posts a view needs.
pub(crate) enum Window {
    /// A list, newest first: `drafts`, `published`, `attention` or `list`.
    List { view: ListView, page: Page<uuid::Uuid> },
    /// Pending posts, earliest first, keyed by `(due_at, id)`.
    Queue { page: Page<(i64, uuid::Uuid)> },
    /// Dated posts in `[from, to)`, grouped by local day in `zone`.
    Calendar {
        from: i64,
        to: i64,
        zone: String,
        per_day: i64,
    },
    /// Views that only need the counts.
    Counts,
}

/// Which page of a list: the first, the one after a row, or the one before it. A page names one
/// cursor only, so its URL stays the same length however deep the reader pages.
#[derive(Clone, Copy)]
pub(crate) enum Page<K> {
    First,
    After(K),
    Before(K),
}

impl<K> Page<K> {
    /// `after` or `before`, never both; a malformed cursor is a 422.
    fn parse(cursor: (Option<&str>, Option<&str>), key: impl Fn(&str) -> Option<K>) -> laravel::Result<Self> {
        let invalid = || laravel::abort(422);
        match cursor {
            (None, None) => Ok(Self::First),
            (Some(after), None) => key(after).map(Self::After).ok_or_else(invalid),
            (None, Some(before)) => key(before).map(Self::Before).ok_or_else(invalid),
            (Some(_), Some(_)) => Err(invalid()),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum ListView {
    Drafts,
    Published,
    Attention,
    All,
}

impl Window {
    /// Reads the window a page request names. `None` for a calendar view without a window yet:
    /// the browser asks for one in the reader's own time zone.
    pub(crate) fn parse(
        view: Option<&str>,
        cursor: (Option<&str>, Option<&str>),
        window: (Option<&str>, Option<&str>, Option<&str>),
    ) -> laravel::Result<Self> {
        let invalid = || laravel::abort(422);
        let list = |view| -> laravel::Result<Self> {
            Ok(Self::List {
                view,
                page: Page::parse(cursor, parse_id)?,
            })
        };
        match view {
            None | Some("list") => list(ListView::All),
            Some("drafts") => list(ListView::Drafts),
            Some("published") => list(ListView::Published),
            Some("attention") => list(ListView::Attention),
            Some("queue") => Ok(Self::Queue {
                page: Page::parse(cursor, |cursor| {
                    let (due, id) = cursor.split_once('_')?;
                    Some((due.parse().ok()?, parse_id(id)?))
                })?,
            }),
            Some(view @ ("week" | "month")) => match window {
                (Some(from), Some(to), Some(zone)) => {
                    let known = jiff::tz::TimeZone::get(zone).is_ok_and(|zone| zone.iana_name().is_some());
                    let (Some(from), Some(to)) = (instant(from), instant(to)) else {
                        return Err(invalid());
                    };
                    let (max, per_day) = if view == "month" {
                        (MAX_MONTH_WINDOW, MONTH_PER_DAY)
                    } else {
                        (MAX_WEEK_WINDOW, WEEK_PER_DAY)
                    };
                    let span = to.checked_sub(from);
                    if !known || !span.is_some_and(|span| (1..=max).contains(&span)) {
                        return Err(invalid());
                    }
                    Ok(Self::Calendar {
                        from,
                        to,
                        zone: zone.to_owned(),
                        per_day,
                    })
                }
                (None, None, None) => Ok(Self::Counts),
                _ => Err(invalid()),
            },
            Some(_) => Ok(Self::Counts),
        }
    }
}

/// A Unix second the calendar can name: digits only, inside the range a date can be written in.
fn instant(value: &str) -> Option<i64> {
    let second = value.parse::<i64>().ok()?;
    jiff::Timestamp::from_second(second).ok().map(|_| second)
}

fn parse_id(value: &str) -> Option<uuid::Uuid> {
    uuid::Uuid::parse_str(value).ok().filter(|id| id.get_version_num() == 7)
}

/// How many posts each list holds, over the whole workspace channel the reader can see.
#[derive(Serialize, Default)]
pub(crate) struct Counts {
    drafts: i64,
    queue: i64,
    published: i64,
    attention: i64,
    /// Every post: the "All posts" list.
    all: i64,
    scheduled: i64,
    /// Queued or being sent now.
    queued: i64,
    failed: i64,
    uncertain: i64,
    /// Posts that were not delivered by the mock driver.
    measured: i64,
    #[serde(skip)]
    undated: i64,
}

#[derive(FromRow)]
struct Tally {
    state: String,
    dated: bool,
    count: i64,
}

impl Counts {
    fn add(&mut self, tally: Tally) {
        let n = tally.count;
        self.all += n;
        match tally.state.as_str() {
            "draft" => {
                self.drafts += n;
                if !tally.dated {
                    self.undated += n;
                }
            }
            "published" => self.published += n,
            "scheduled" => self.scheduled += n,
            "queued" | "publishing" => self.queued += n,
            "failed" => self.failed += n,
            "uncertain" => self.uncertain += n,
            _ => {}
        }
        if matches!(tally.state.as_str(), "queued" | "scheduled" | "publishing") {
            self.queue += n;
        }
        if matches!(tally.state.as_str(), "failed" | "uncertain") {
            self.attention += n;
        }
        if tally.state != "mocked" {
            self.measured += n;
        }
    }
}

/// One local day of a calendar window: how many posts it holds, of which the page lists at most
/// the window's per-day limit.
#[derive(Serialize, FromRow)]
pub(crate) struct Day {
    day: String,
    total: i64,
}

#[derive(Serialize)]
pub(crate) struct Calendar {
    days: Vec<Day>,
    /// Drafts without a date, all of them; the page lists the newest ones.
    undated: i64,
}

pub(crate) struct Read {
    pub posts: Vec<Entry>,
    pub next_cursor: Option<String>,
    pub prev_cursor: Option<String>,
    pub counts: Counts,
    pub calendar: Option<Calendar>,
}

// Column list shared by every page query: `d` is the delivery, `p` the post, `u` its author.
macro_rules! columns {
    () => {
        "p.id,p.network,p.revision,p.body,(SELECT string_agg(m.media_id::text,',' ORDER BY m.position) FROM post_media m WHERE m.post_id=p.id) AS media_ids,d.state,d.due_at,d.zone,d.external_id,d.error,d.driver,
         p.visibility,p.created_by,d.scheduled_by,d.account_id,u.name AS author"
    };
}
// The reader sees what is shared with the workspace and their own private rows.
macro_rules! visible {
    () => {
        "(p.visibility='workspace' OR p.created_by=$2)"
    };
}
// A list driven by the post keyset: every post. `<` with `DESC` reads
// the page after a cursor; `>` with `ASC` reads the page before it, nearest first.
macro_rules! by_post {
    ($cmp:literal, $dir:literal) => {
        concat!(
            "SELECT ",
            columns!(),
            " FROM posts p
             CROSS JOIN LATERAL (SELECT * FROM publications WHERE post_id=p.id OFFSET 0) d
             JOIN users u ON u.id=p.created_by
             WHERE p.workspace_id=$1 AND p.network=$3 AND ",
            visible!(),
            " AND ($4::uuid IS NULL OR p.id",
            $cmp,
            "$4) ORDER BY p.workspace_id ",
            $dir,
            ", p.network ",
            $dir,
            ", p.id ",
            $dir,
            " LIMIT $5"
        )
    };
}
macro_rules! by_post_all {
    ($cmp:literal, $dir:literal) => {
        concat!(
            "SELECT ",
            columns!(),
            " FROM posts p
             CROSS JOIN LATERAL (SELECT * FROM publications WHERE post_id=p.id OFFSET 0) d
             JOIN users u ON u.id=p.created_by
             WHERE p.workspace_id=$1 AND ",
            visible!(),
            " AND ($3::uuid IS NULL OR p.id",
            $cmp,
            "$3) ORDER BY p.id ",
            $dir,
            " LIMIT $4"
        )
    };
}
// A list of the posts in one delivery state, newest first.
macro_rules! by_state {
    ($state:literal, $cmp:literal, $dir:literal) => {
        concat!(
            "SELECT ",
            columns!(),
            " FROM publications d
             CROSS JOIN LATERAL (SELECT * FROM posts WHERE id=d.post_id OFFSET 0) p
             JOIN users u ON u.id=p.created_by
             WHERE d.workspace_id=$1 AND d.network=$3 AND d.state='",
            $state,
            "' AND ",
            visible!(),
            " AND ($4::uuid IS NULL OR d.post_id",
            $cmp,
            "$4) ORDER BY d.workspace_id ",
            $dir,
            ", d.network ",
            $dir,
            ", d.state ",
            $dir,
            ", d.post_id ",
            $dir,
            " LIMIT $5"
        )
    };
}
macro_rules! by_state_all {
    ($state:literal, $cmp:literal, $dir:literal) => {
        concat!(
            "SELECT ",
            columns!(),
            " FROM publications d
             CROSS JOIN LATERAL (SELECT * FROM posts WHERE id=d.post_id OFFSET 0) p
             JOIN users u ON u.id=p.created_by
             WHERE d.workspace_id=$1 AND d.state='",
            $state,
            "' AND ",
            visible!(),
            " AND ($3::uuid IS NULL OR d.post_id",
            $cmp,
            "$3) ORDER BY d.post_id ",
            $dir,
            " LIMIT $4"
        )
    };
}

// Two states, each read from its own index range and merged.
macro_rules! attention {
    ($cmp:literal, $dir:literal) => {
        concat!(
            "SELECT ",
            columns!(),
            " FROM (
                (SELECT post_id FROM publications WHERE workspace_id=$1 AND network=$3 AND state='failed'
                    AND ($4::uuid IS NULL OR post_id",
            $cmp,
            "$4)
                    ORDER BY workspace_id ",
            $dir,
            ", network ",
            $dir,
            ", state ",
            $dir,
            ", post_id ",
            $dir,
            ")
                UNION ALL
                (SELECT post_id FROM publications WHERE workspace_id=$1 AND network=$3 AND state='uncertain'
                    AND ($4::uuid IS NULL OR post_id",
            $cmp,
            "$4)
                    ORDER BY workspace_id ",
            $dir,
            ", network ",
            $dir,
            ", state ",
            $dir,
            ", post_id ",
            $dir,
            ")
             ) x
             CROSS JOIN LATERAL (SELECT * FROM posts WHERE id=x.post_id OFFSET 0) p
             JOIN publications d ON d.post_id=x.post_id
             JOIN users u ON u.id=p.created_by
             WHERE ",
            visible!(),
            " ORDER BY x.post_id ",
            $dir,
            " LIMIT $5"
        )
    };
}
macro_rules! attention_all {
    ($cmp:literal, $dir:literal) => {
        concat!(
            "SELECT ",
            columns!(),
            " FROM publications d
             CROSS JOIN LATERAL (SELECT * FROM posts WHERE id=d.post_id OFFSET 0) p
             JOIN users u ON u.id=p.created_by
             WHERE d.workspace_id=$1 AND d.state IN ('failed','uncertain') AND ",
            visible!(),
            " AND ($3::uuid IS NULL OR d.post_id",
            $cmp,
            "$3) ORDER BY d.post_id ",
            $dir,
            " LIMIT $4"
        )
    };
}
macro_rules! queue {
    ($cmp:literal, $dir:literal) => {
        concat!(
            "SELECT ",
            columns!(),
            " FROM publications d
             CROSS JOIN LATERAL (SELECT * FROM posts WHERE id=d.post_id OFFSET 0) p
             JOIN users u ON u.id=p.created_by
             WHERE d.workspace_id=$1 AND d.network=$3 AND d.state IN ('queued','scheduled','publishing') AND ",
            visible!(),
            " AND ($4::bigint IS NULL OR (d.due_at, d.post_id) ",
            $cmp,
            " ($4, $5))
             ORDER BY d.workspace_id ",
            $dir,
            ", d.network ",
            $dir,
            ", d.due_at ",
            $dir,
            ", d.post_id ",
            $dir,
            " LIMIT $6"
        )
    };
}
macro_rules! queue_all {
    ($cmp:literal, $dir:literal) => {
        concat!(
            "SELECT ",
            columns!(),
            " FROM publications d
             CROSS JOIN LATERAL (SELECT * FROM posts WHERE id=d.post_id OFFSET 0) p
             JOIN users u ON u.id=p.created_by
             WHERE d.workspace_id=$1 AND d.state IN ('queued','scheduled','publishing') AND ",
            visible!(),
            " AND ($3::bigint IS NULL OR (d.due_at, d.post_id) ",
            $cmp,
            " ($3, $4))
             ORDER BY d.due_at ",
            $dir,
            ", d.post_id ",
            $dir,
            " LIMIT $5"
        )
    };
}

/// A page query in reading order and its mirror, which reads the page before a cursor.
struct Paged {
    forward: &'static str,
    backward: &'static str,
}
const ALL: Paged = Paged {
    forward: by_post!("<", "DESC"),
    backward: by_post!(">", "ASC"),
};
const ALL_ALL: Paged = Paged {
    forward: by_post_all!("<", "DESC"),
    backward: by_post_all!(">", "ASC"),
};
const DRAFTS: Paged = Paged {
    forward: by_state!("draft", "<", "DESC"),
    backward: by_state!("draft", ">", "ASC"),
};
const DRAFTS_ALL: Paged = Paged {
    forward: by_state_all!("draft", "<", "DESC"),
    backward: by_state_all!("draft", ">", "ASC"),
};
const PUBLISHED: Paged = Paged {
    forward: by_state!("published", "<", "DESC"),
    backward: by_state!("published", ">", "ASC"),
};
const PUBLISHED_ALL: Paged = Paged {
    forward: by_state_all!("published", "<", "DESC"),
    backward: by_state_all!("published", ">", "ASC"),
};
const ATTENTION: Paged = Paged {
    forward: attention!("<", "DESC"),
    backward: attention!(">", "ASC"),
};
const ATTENTION_ALL: Paged = Paged {
    forward: attention_all!("<", "DESC"),
    backward: attention_all!(">", "ASC"),
};
const QUEUE: Paged = Paged {
    forward: queue!(">", "ASC"),
    backward: queue!("<", "DESC"),
};
const QUEUE_ALL: Paged = Paged {
    forward: queue_all!(">", "ASC"),
    backward: queue_all!("<", "DESC"),
};
// The dated posts of a window, ranked within each local day. The window function needs every
// row of the window for the exact day totals; the per-day limit bounds what the page receives,
// while every non-empty day keeps a rank = 1 row carrying its exact `r.total`.
const CALENDAR_POSTS: &str = concat!(
    "WITH ranked AS (
        SELECT d.post_id, l.day,
               row_number() OVER (PARTITION BY l.day ORDER BY d.due_at, d.post_id) AS rank,
               count(*) OVER (PARTITION BY l.day) AS total
        FROM publications d
        CROSS JOIN LATERAL (SELECT visibility, created_by FROM posts WHERE id=d.post_id OFFSET 0) p
        CROSS JOIN LATERAL (SELECT to_char(to_timestamp(d.due_at) AT TIME ZONE $6, 'YYYY-MM-DD') AS day) l
        WHERE d.workspace_id=$1 AND d.network=$3 AND d.due_at IS NOT NULL AND d.state<>'cancelled'
          AND d.due_at>=$4 AND d.due_at<$5 AND ",
    visible!(),
    "
    )
    SELECT p.id,p.network,p.revision,p.body,(SELECT string_agg(m.media_id::text,',' ORDER BY m.position) FROM post_media m WHERE m.post_id=p.id) AS media_ids,d.state,d.due_at,d.zone,d.external_id,d.error,d.driver,
         p.visibility,p.created_by,d.scheduled_by,d.account_id,u.name AS author,
         r.day AS calendar_day, r.total AS calendar_total
     FROM ranked r JOIN posts p ON p.id=r.post_id JOIN publications d ON d.post_id=r.post_id
     JOIN users u ON u.id=p.created_by
     WHERE r.rank<=$7 ORDER BY d.due_at, d.post_id"
);
const CALENDAR_POSTS_ALL: &str = concat!(
    "WITH ranked AS (
        SELECT d.post_id, l.day,
               row_number() OVER (PARTITION BY l.day ORDER BY d.due_at, d.post_id) AS rank,
               count(*) OVER (PARTITION BY l.day) AS total
        FROM publications d
        CROSS JOIN LATERAL (SELECT visibility, created_by FROM posts WHERE id=d.post_id OFFSET 0) p
        CROSS JOIN LATERAL (SELECT to_char(to_timestamp(d.due_at) AT TIME ZONE $5, 'YYYY-MM-DD') AS day) l
        WHERE d.workspace_id=$1 AND d.due_at IS NOT NULL AND d.state<>'cancelled'
          AND d.due_at>=$3 AND d.due_at<$4 AND ",
    visible!(),
    "
    )
    SELECT p.id,p.network,p.revision,p.body,(SELECT string_agg(m.media_id::text,',' ORDER BY m.position) FROM post_media m WHERE m.post_id=p.id) AS media_ids,d.state,d.due_at,d.zone,d.external_id,d.error,d.driver,
         p.visibility,p.created_by,d.scheduled_by,d.account_id,u.name AS author,
         r.day AS calendar_day, r.total AS calendar_total
     FROM ranked r JOIN posts p ON p.id=r.post_id JOIN publications d ON d.post_id=r.post_id
     JOIN users u ON u.id=p.created_by
     WHERE r.rank<=$6 ORDER BY d.due_at, d.post_id"
);
const UNDATED_POSTS: &str = concat!(
    "SELECT ",
    columns!(),
    " FROM publications d
     CROSS JOIN LATERAL (SELECT * FROM posts WHERE id=d.post_id OFFSET 0) p
     JOIN users u ON u.id=p.created_by
     WHERE d.workspace_id=$1 AND d.network=$3 AND d.state='draft' AND d.due_at IS NULL AND ",
    visible!(),
    " ORDER BY d.workspace_id DESC, d.network DESC, d.state DESC, d.post_id DESC LIMIT $4"
);
const UNDATED_POSTS_ALL: &str = concat!(
    "SELECT ",
    columns!(),
    " FROM publications d
     CROSS JOIN LATERAL (SELECT * FROM posts WHERE id=d.post_id OFFSET 0) p
     JOIN users u ON u.id=p.created_by
     WHERE d.workspace_id=$1 AND d.state='draft' AND d.due_at IS NULL AND ",
    visible!(),
    " ORDER BY d.post_id DESC LIMIT $3"
);
// Exact counts read every visible row of the channel once: O(n) for the workspace channel, never
// for other tenants. A maintained counter would put one hot row behind every delivery update.
const COUNTS: &str = concat!(
    "SELECT d.state, d.due_at IS NOT NULL AS dated, count(*) AS count
     FROM publications d JOIN posts p ON p.id=d.post_id
     WHERE d.workspace_id=$1 AND d.network=$3 AND ",
    visible!(),
    " GROUP BY d.state, dated"
);
const COUNTS_ALL: &str = concat!(
    "SELECT d.state, d.due_at IS NOT NULL AS dated, count(*) AS count
     FROM publications d JOIN posts p ON p.id=d.post_id
     WHERE d.workspace_id=$1 AND ",
    visible!(),
    " GROUP BY d.state, dated"
);

#[derive(Clone, Copy)]
pub(crate) struct Scope {
    pub workspace: uuid::Uuid,
    pub user: uuid::Uuid,
    pub network: Option<&'static str>,
}

pub(crate) async fn read(
    tx: &mut Transaction<'_>,
    access: Access,
    scope: Scope,
    window: &Window,
    shared: (bool, bool),
) -> laravel::Result<Read> {
    let mut counts = Counts::default();
    let tallies = match scope.network {
        Some(network) => {
            tx.query(COUNTS)
                .bind(scope.workspace)
                .bind(scope.user)
                .bind(network)
                .select_as::<Tally>()
                .await?
        }
        None => {
            tx.query(COUNTS_ALL)
                .bind(scope.workspace)
                .bind(scope.user)
                .select_as::<Tally>()
                .await?
        }
    };
    for tally in tallies {
        counts.add(tally);
    }
    let mut cursors = (None, None);
    let (rows, calendar) = match window {
        Window::List { view, page } => {
            let sql = match (view, scope.network.is_some()) {
                (ListView::All, true) => ALL,
                (ListView::All, false) => ALL_ALL,
                (ListView::Drafts, true) => DRAFTS,
                (ListView::Drafts, false) => DRAFTS_ALL,
                (ListView::Published, true) => PUBLISHED,
                (ListView::Published, false) => PUBLISHED_ALL,
                (ListView::Attention, true) => ATTENTION,
                (ListView::Attention, false) => ATTENTION_ALL,
            };
            let (rows, next, prev) = paged(tx, scope, &sql, *page, Key::Post, |post| post.id().to_string()).await?;
            cursors = (next, prev);
            (rows, None)
        }
        Window::Queue { page } => {
            let sql = if scope.network.is_some() { &QUEUE } else { &QUEUE_ALL };
            let (rows, next, prev) = paged(tx, scope, sql, *page, Key::Due, |post| {
                format!("{}_{}", post.due_at().unwrap_or_default(), post.id())
            })
            .await?;
            cursors = (next, prev);
            (rows, None)
        }
        Window::Calendar {
            from,
            to,
            zone,
            per_day,
        } => {
            let raw_rows = match scope.network {
                Some(network) => {
                    tx.query(CALENDAR_POSTS)
                        .bind(scope.workspace)
                        .bind(scope.user)
                        .bind(network)
                        .bind(from)
                        .bind(to)
                        .bind(zone)
                        .bind(per_day)
                        .select()
                        .await?
                }
                None => {
                    tx.query(CALENDAR_POSTS_ALL)
                        .bind(scope.workspace)
                        .bind(scope.user)
                        .bind(from)
                        .bind(to)
                        .bind(zone)
                        .bind(per_day)
                        .select()
                        .await?
                }
            };
            let mut rows = Vec::with_capacity(raw_rows.len());
            let mut day_totals = BTreeMap::new();
            for row in raw_rows {
                let day: String = row.try_get("calendar_day")?;
                let total: i64 = row.try_get("calendar_total")?;
                day_totals.entry(day).or_insert(total);
                rows.push(Listed::from_row(&row)?);
            }
            let days = day_totals.into_iter().map(|(day, total)| Day { day, total }).collect();
            let undated = if counts.undated == 0 {
                Vec::new()
            } else {
                match scope.network {
                    Some(network) => {
                        tx.query(UNDATED_POSTS)
                            .bind(scope.workspace)
                            .bind(scope.user)
                            .bind(network)
                            .bind(UNDATED)
                            .select_as::<Listed>()
                            .await?
                    }
                    None => {
                        tx.query(UNDATED_POSTS_ALL)
                            .bind(scope.workspace)
                            .bind(scope.user)
                            .bind(UNDATED)
                            .select_as::<Listed>()
                            .await?
                    }
                }
            };
            rows.extend(undated);
            (
                rows,
                Some(Calendar {
                    days,
                    undated: counts.undated,
                }),
            )
        }
        Window::Counts => (Vec::new(), None),
    };
    let (next_cursor, prev_cursor) = cursors;
    let mut thread_items_by_post = load_thread_items(tx, &rows).await?;
    Ok(Read {
        posts: rows
            .into_iter()
            .map(|post| {
                let post_shared = if post.network() == "threads" {
                    shared.1
                } else {
                    shared.0
                };
                let items = thread_items_by_post.remove(&post.id()).unwrap_or_default();
                Entry::new(access, scope.user, post, items, post_shared)
            })
            .collect(),
        next_cursor,
        prev_cursor,
        counts,
        calendar,
    })
}

#[derive(FromRow)]
struct ThreadItemRow {
    post_id: uuid::Uuid,
    position: i16,
    body: String,
    state: String,
    external_id: Option<String>,
    error: Option<String>,
    media_ids: Option<String>,
}

async fn load_thread_items(
    tx: &mut Transaction<'_>,
    posts: &[Listed],
) -> laravel::Result<HashMap<uuid::Uuid, Vec<ListedThreadItem>>> {
    let threads_ids: Vec<String> = posts
        .iter()
        .filter(|post| post.network() == "threads")
        .map(|post| post.id().to_string())
        .collect();
    if threads_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let id_list = threads_ids.join(",");
    let rows = tx
        .query(
            "SELECT i.post_id,i.position,i.body,i.state,i.external_id,i.error,
                (SELECT string_agg(m.media_id::text,',' ORDER BY m.position)
                 FROM post_thread_item_media m
                 WHERE m.post_id=i.post_id AND m.item_position=i.position) AS media_ids
             FROM post_thread_items i
             WHERE i.post_id=ANY(string_to_array($1,',')::uuid[])
             ORDER BY i.post_id,i.position",
        )
        .bind(&id_list)
        .select_as::<ThreadItemRow>()
        .await?;
    let mut grouped: HashMap<uuid::Uuid, Vec<ListedThreadItem>> = HashMap::new();
    for row in rows {
        grouped.entry(row.post_id).or_default().push(ListedThreadItem {
            position: row.position,
            body: row.body,
            media_ids: crate::media::ids(row.media_ids),
            state: row.state,
            external_id: row.external_id,
            error: row.error,
        });
    }
    Ok(grouped)
}

/// A page cursor's columns, bound after workspace/user/(optional network).
enum Key {
    Post(Option<uuid::Uuid>),
    Due(Option<(i64, uuid::Uuid)>),
}

async fn rows(tx: &mut Transaction<'_>, scope: Scope, sql: &'static str, key: Key) -> laravel::Result<Vec<Listed>> {
    let query = tx.query(sql).bind(scope.workspace).bind(scope.user);
    let query = match scope.network {
        Some(network) => query.bind(network),
        None => query,
    };
    let query = match key {
        Key::Post(id) => query.bind(id),
        Key::Due(cursor) => query.bind(cursor.map(|(due, _)| due)).bind(cursor.map(|(_, id)| id)),
    };
    query.bind((PAGE_SIZE + 1) as i64).select_as::<Listed>().await
}

/// One page and the cursors of the pages next to it. Each read probes one row past the page to
/// learn whether more follow. A page before a cursor that reaches the start of the list is shown
/// as the first page instead, so stepping back never ends on a short page.
async fn paged<K: Copy>(
    tx: &mut Transaction<'_>,
    scope: Scope,
    sql: &Paged,
    page: Page<K>,
    key: fn(Option<K>) -> Key,
    cursor: fn(&Listed) -> String,
) -> laravel::Result<(Vec<Listed>, Option<String>, Option<String>)> {
    let after = match page {
        Page::Before(at) => {
            let mut before = rows(tx, scope, sql.backward, key(Some(at))).await?;
            if before.len() > PAGE_SIZE {
                before.truncate(PAGE_SIZE);
                before.reverse();
                let (prev, next) = (before.first().map(cursor), before.last().map(cursor));
                return Ok((before, next, prev));
            }
            None
        }
        Page::After(at) => Some(at),
        Page::First => None,
    };
    let mut page = rows(tx, scope, sql.forward, key(after)).await?;
    if let (Some(at), true) = (after, page.is_empty()) {
        // Every row after the cursor has gone since the link was made: show the last page.
        let mut last = rows(tx, scope, sql.backward, key(Some(at))).await?;
        let more = last.len() > PAGE_SIZE;
        last.truncate(PAGE_SIZE);
        last.reverse();
        let prev = if more { last.first().map(cursor) } else { None };
        return Ok((last, None, prev));
    }
    let more = page.len() > PAGE_SIZE;
    page.truncate(PAGE_SIZE);
    let next = if more { page.last().map(cursor) } else { None };
    let prev = after.and(page.first().map(cursor));
    Ok((page, next, prev))
}
