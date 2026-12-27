//! The bounded window of posts the Social page shows: one keyset page of a list, one page of the
//! queue, or one calendar window, plus the workspace's exact counts per list.
//!
//! Every query starts from an index range of one workspace and network, then looks up each row's
//! partner by primary key. The `OFFSET 0` fences keep the planner from turning that into a merge
//! join over a whole primary key, which reads every tenant's newer rows before the first match.

use super::{
    access::Access,
    application::{Author, Entry, Listed},
};
use laravel::db::{FromRow, Transaction};
use serde::Serialize;

pub(crate) const PAGE_SIZE: usize = 50;
/// The widest calendar window a request may ask for: a month view with its leading and trailing
/// weeks spans at most 42 days, plus a day either side for any time zone.
const MAX_WINDOW: i64 = 44 * 86_400;
/// Posts shown per local day: a month cell lists three, a week column more before it says how
/// many it left out.
const MONTH_PER_DAY: i64 = 3;
const WEEK_PER_DAY: i64 = 50;
/// Undated drafts listed beside the calendar; the panel shows the exact total.
const UNDATED: i64 = 50;

/// What part of the posts a view needs.
pub(crate) enum Window {
    /// A list, newest first: `ideas`, `drafts`, `published`, `attention` or `list`.
    List { view: ListView, after: Option<uuid::Uuid> },
    /// Pending posts, earliest first, after `(due_at, id)`.
    Queue { after: Option<(i64, uuid::Uuid)> },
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

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum ListView {
    Ideas,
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
        after: Option<&str>,
        window: (Option<&str>, Option<&str>, Option<&str>),
    ) -> laravel::Result<Self> {
        let invalid = || laravel::abort(422);
        let list = |view| -> laravel::Result<Self> {
            let after = after.map(|cursor| parse_id(cursor).ok_or_else(invalid)).transpose()?;
            Ok(Self::List { view, after })
        };
        match view {
            None | Some("list") => list(ListView::All),
            Some("ideas") => list(ListView::Ideas),
            Some("drafts") => list(ListView::Drafts),
            Some("published") => list(ListView::Published),
            Some("attention") => list(ListView::Attention),
            Some("queue") => {
                let after = after
                    .map(|cursor| {
                        let (due, id) = cursor.split_once('_')?;
                        Some((due.parse().ok()?, parse_id(id)?))
                    })
                    .map(|cursor| cursor.ok_or_else(invalid))
                    .transpose()?;
                Ok(Self::Queue { after })
            }
            Some(view @ ("week" | "month")) => match window {
                (Some(from), Some(to), Some(zone)) => {
                    let known = jiff::tz::TimeZone::get(zone).is_ok_and(|zone| zone.iana_name().is_some());
                    let (Some(from), Some(to)) = (instant(from), instant(to)) else {
                        return Err(invalid());
                    };
                    let span = to.checked_sub(from);
                    if !known || !span.is_some_and(|span| (1..=MAX_WINDOW).contains(&span)) {
                        return Err(invalid());
                    }
                    let per_day = if view == "month" { MONTH_PER_DAY } else { WEEK_PER_DAY };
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
    ideas: i64,
    drafts: i64,
    queue: i64,
    published: i64,
    attention: i64,
    /// Every post that is not an idea: the "All posts" list.
    all: i64,
    scheduled: i64,
    /// Queued or being sent now.
    queued: i64,
    failed: i64,
    uncertain: i64,
    /// Posts that are not ideas and were not delivered by the mock driver.
    measured: i64,
    #[serde(skip)]
    undated: i64,
}

#[derive(FromRow)]
struct Tally {
    idea: bool,
    state: String,
    dated: bool,
    count: i64,
}

impl Counts {
    fn add(&mut self, tally: Tally) {
        let n = tally.count;
        if tally.idea {
            self.ideas += n;
            return;
        }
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
    pub counts: Counts,
    pub calendar: Option<Calendar>,
}

// Column list shared by every page query: `d` is the delivery, `p` the post, `u` its author.
macro_rules! columns {
    () => {
        "p.id,p.revision,p.body,p.media_id,p.idea,d.state,d.due_at,d.zone,d.external_id,d.error,d.driver,
         p.visibility,p.created_by,d.scheduled_by,u.name AS author"
    };
}
// The reader sees what is shared with the workspace and their own private rows.
macro_rules! visible {
    () => {
        "(p.visibility='workspace' OR p.created_by=$2)"
    };
}
// A list driven by the post keyset: ideas, or every post that is not one.
macro_rules! by_post {
    ($idea:literal) => {
        concat!(
            "SELECT ",
            columns!(),
            " FROM posts p
             CROSS JOIN LATERAL (SELECT * FROM publications WHERE post_id=p.id OFFSET 0) d
             JOIN users u ON u.id=p.created_by
             WHERE p.workspace_id=$1 AND p.network=$3 AND ",
            visible!(),
            " AND p.idea=",
            $idea,
            " AND ($4::uuid IS NULL OR p.id<$4)
             ORDER BY p.workspace_id DESC, p.network DESC, p.id DESC LIMIT $5"
        )
    };
}
// A list of the posts in one delivery state, newest first.
macro_rules! by_state {
    ($state:literal, $ideas:literal) => {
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
            $ideas,
            " AND ($4::uuid IS NULL OR d.post_id<$4)
             ORDER BY d.workspace_id DESC, d.network DESC, d.state DESC, d.post_id DESC LIMIT $5"
        )
    };
}

const IDEAS: &str = by_post!("true");
const ALL: &str = by_post!("false");
const DRAFTS: &str = by_state!("draft", " AND NOT p.idea");
const PUBLISHED: &str = by_state!("published", "");
// Two states, each read newest first from its own index range and merged.
const ATTENTION: &str = concat!(
    "SELECT ",
    columns!(),
    " FROM (
        (SELECT post_id FROM publications WHERE workspace_id=$1 AND network=$3 AND state='failed'
            AND ($4::uuid IS NULL OR post_id<$4)
            ORDER BY workspace_id DESC, network DESC, state DESC, post_id DESC)
        UNION ALL
        (SELECT post_id FROM publications WHERE workspace_id=$1 AND network=$3 AND state='uncertain'
            AND ($4::uuid IS NULL OR post_id<$4)
            ORDER BY workspace_id DESC, network DESC, state DESC, post_id DESC)
     ) x
     CROSS JOIN LATERAL (SELECT * FROM posts WHERE id=x.post_id OFFSET 0) p
     JOIN publications d ON d.post_id=x.post_id
     JOIN users u ON u.id=p.created_by
     WHERE ",
    visible!(),
    " ORDER BY x.post_id DESC LIMIT $5"
);
const QUEUE: &str = concat!(
    "SELECT ",
    columns!(),
    " FROM publications d
     CROSS JOIN LATERAL (SELECT * FROM posts WHERE id=d.post_id OFFSET 0) p
     JOIN users u ON u.id=p.created_by
     WHERE d.workspace_id=$1 AND d.network=$3 AND d.state IN ('queued','scheduled','publishing') AND ",
    visible!(),
    " AND ($4::bigint IS NULL OR (d.due_at, d.post_id) > ($4, $5))
     ORDER BY d.workspace_id, d.network, d.due_at, d.post_id LIMIT $6"
);
// The dated posts of a window, ranked within each local day. The window function needs every
// row of the window for the exact day totals; the per-day limit bounds what the page receives.
macro_rules! in_window {
    ($select:literal, $tail:literal) => {
        concat!(
            "WITH ranked AS (
                SELECT d.post_id, l.day,
                       row_number() OVER (PARTITION BY l.day ORDER BY d.due_at, d.post_id) AS rank,
                       count(*) OVER (PARTITION BY l.day) AS total
                FROM publications d
                CROSS JOIN LATERAL (SELECT idea, visibility, created_by FROM posts WHERE id=d.post_id OFFSET 0) p
                CROSS JOIN LATERAL (SELECT to_char(to_timestamp(d.due_at) AT TIME ZONE $6, 'YYYY-MM-DD') AS day) l
                WHERE d.workspace_id=$1 AND d.network=$3 AND d.due_at IS NOT NULL AND d.state<>'cancelled'
                  AND d.due_at>=$4 AND d.due_at<$5 AND NOT p.idea AND ",
            visible!(),
            "
            ) ",
            $select,
            $tail
        )
    };
}
const CALENDAR_POSTS: &str = in_window!(
    "SELECT p.id,p.revision,p.body,p.media_id,p.idea,d.state,d.due_at,d.zone,d.external_id,d.error,d.driver,
         p.visibility,p.created_by,d.scheduled_by,u.name AS author
     FROM ranked r JOIN posts p ON p.id=r.post_id JOIN publications d ON d.post_id=r.post_id
     JOIN users u ON u.id=p.created_by",
    " WHERE r.rank<=$7 ORDER BY d.due_at, d.post_id"
);
const CALENDAR_DAYS: &str = in_window!(
    "SELECT day, max(total) AS total FROM ranked",
    " GROUP BY day ORDER BY day"
);
const UNDATED_POSTS: &str = concat!(
    "SELECT ",
    columns!(),
    " FROM publications d
     CROSS JOIN LATERAL (SELECT * FROM posts WHERE id=d.post_id OFFSET 0) p
     JOIN users u ON u.id=p.created_by
     WHERE d.workspace_id=$1 AND d.network=$3 AND d.state='draft' AND d.due_at IS NULL AND NOT p.idea AND ",
    visible!(),
    " ORDER BY d.workspace_id DESC, d.network DESC, d.state DESC, d.post_id DESC LIMIT $4"
);
// Exact counts read every visible row of the channel once: O(n) for the workspace channel, never
// for other tenants. A maintained counter would put one hot row behind every delivery update.
const COUNTS: &str = concat!(
    "SELECT p.idea, d.state, d.due_at IS NOT NULL AS dated, count(*) AS count
     FROM publications d JOIN posts p ON p.id=d.post_id
     WHERE d.workspace_id=$1 AND d.network=$3 AND ",
    visible!(),
    " GROUP BY p.idea, d.state, dated"
);

pub(crate) async fn read(
    tx: &mut Transaction<'_>,
    access: Access,
    author: Author,
    window: &Window,
    shared: bool,
) -> laravel::Result<Read> {
    let mut counts = Counts::default();
    for tally in tx
        .query(COUNTS)
        .bind(author.workspace)
        .bind(author.user)
        .bind(author.network())
        .select_as::<Tally>()
        .await?
    {
        counts.add(tally);
    }
    let probe = (PAGE_SIZE + 1) as i64;
    let (rows, calendar) = match window {
        Window::List { view, after } => {
            let sql = match view {
                ListView::Ideas => IDEAS,
                ListView::All => ALL,
                ListView::Drafts => DRAFTS,
                ListView::Published => PUBLISHED,
                ListView::Attention => ATTENTION,
            };
            let rows = tx
                .query(sql)
                .bind(author.workspace)
                .bind(author.user)
                .bind(author.network())
                .bind(after)
                .bind(probe)
                .select_as::<Listed>()
                .await?;
            (rows, None)
        }
        Window::Queue { after } => {
            let rows = tx
                .query(QUEUE)
                .bind(author.workspace)
                .bind(author.user)
                .bind(author.network())
                .bind(after.map(|(due, _)| due))
                .bind(after.map(|(_, id)| id))
                .bind(probe)
                .select_as::<Listed>()
                .await?;
            (rows, None)
        }
        Window::Calendar {
            from,
            to,
            zone,
            per_day,
        } => {
            let mut rows = tx
                .query(CALENDAR_POSTS)
                .bind(author.workspace)
                .bind(author.user)
                .bind(author.network())
                .bind(from)
                .bind(to)
                .bind(zone)
                .bind(per_day)
                .select_as::<Listed>()
                .await?;
            let days = tx
                .query(CALENDAR_DAYS)
                .bind(author.workspace)
                .bind(author.user)
                .bind(author.network())
                .bind(from)
                .bind(to)
                .bind(zone)
                .select_as::<Day>()
                .await?;
            rows.extend(
                tx.query(UNDATED_POSTS)
                    .bind(author.workspace)
                    .bind(author.user)
                    .bind(author.network())
                    .bind(UNDATED)
                    .select_as::<Listed>()
                    .await?,
            );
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
    let paged = matches!(window, Window::List { .. } | Window::Queue { .. });
    let mut rows = rows;
    let next_cursor = if paged && rows.len() > PAGE_SIZE {
        rows.truncate(PAGE_SIZE);
        rows.last().map(|post| match window {
            Window::Queue { .. } => format!("{}_{}", post.due_at().unwrap_or_default(), post.id()),
            _ => post.id().to_string(),
        })
    } else {
        None
    };
    Ok(Read {
        posts: rows
            .into_iter()
            .map(|post| Entry::new(access, author.user, post, shared))
            .collect(),
        next_cursor,
        counts,
        calendar,
    })
}
