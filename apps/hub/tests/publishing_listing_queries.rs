//! The Social page runs a bounded, view-scoped number of statements however many posts a
//! workspace holds: each read is one bounded query, never one per post. Kept in its own test
//! binary because the query listener sees every connection in the process.

mod support;

use app::models::User;
use laravel::{db, http::StatusCode, testing::prelude::*};
use serde_json::json;
use std::sync::{Arc, Mutex};
use support::create_workspace;

async fn seed(workspace: uuid::Uuid, author: uuid::Uuid, count: i64) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        tx.query(
            "INSERT INTO posts(workspace_id,user_id,request_key,body,network,visibility,created_by)
             SELECT $1,$2,'q'||g,'Post '||g,'linkedin','workspace',$2 FROM generate_series(1,$3) g",
        )
        .bind(workspace)
        .bind(author)
        .bind(count)
        .statement()
        .await?;
        tx.query(
            "INSERT INTO publications(post_id,state,due_at,zone)
             SELECT id, (ARRAY['scheduled','failed','uncertain','published'])[1 + n % 4],
                    2000000000 + n * 21600, 'UTC'
             FROM (SELECT id, row_number() OVER (ORDER BY id) AS n FROM posts WHERE workspace_id=$1) numbered",
        )
        .bind(workspace)
        .statement()
        .await?;
        Ok(())
    })
    .await
}

fn install_listener() -> Arc<Mutex<Vec<String>>> {
    let queries = Arc::new(Mutex::new(Vec::new()));
    let captured = queries.clone();
    db::listen(move |info| {
        captured.lock().expect("query capture lock").push(info.sql.to_string());
    });
    queries
}

fn take_queries(log: &Arc<Mutex<Vec<String>>>) -> Vec<String> {
    std::mem::take(&mut *log.lock().expect("query capture lock"))
}

fn is_handler_sql(sql: &str) -> bool {
    let upper = sql.trim_start().to_ascii_uppercase();
    if upper == "BEGIN"
        || upper == "COMMIT"
        || upper == "ROLLBACK"
        || upper.starts_with("SAVEPOINT ")
        || upper.starts_with("RELEASE SAVEPOINT ")
        || upper.starts_with("ROLLBACK TO SAVEPOINT ")
    {
        return false;
    }
    // Exclude middleware lookups executed outside publishing::index.
    if sql.contains("from \"platform_administrators\"") || sql.contains("from \"feature_switches\"") {
        return false;
    }
    true
}

fn is_transaction_start(sql: &str) -> bool {
    let upper = sql.trim_start().to_ascii_uppercase();
    upper == "BEGIN" || upper.starts_with("SAVEPOINT ")
}

#[laravel::test]
async fn every_view_runs_a_fixed_number_of_statements(app: Application) -> laravel::Result<()> {
    let log = install_listener();
    let owner = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let small = create_workspace(&app, &owner, "Few").await?;
    let large = create_workspace(&app, &owner, "Many").await?;
    seed(small, owner.id, 7).await?;
    seed(large, owner.id, 400).await?;

    // Baseline before consolidation/scoping:
    //   view=list: 24 total statements (3 transactions)
    //   view=queue: 24 total statements (3 transactions)
    //   view=attention: 24 total statements (3 transactions)
    //   view=month: 26 total statements (3 transactions, duplicate calendar CTE)
    let views = [
        ("view=list", 10usize, true),
        ("view=queue", 10usize, true),
        ("view=attention", 10usize, true),
        ("view=month&from=1999990000&to=2003000000&zone=UTC", 10usize, true),
        ("view=preferences", 12usize, false),
    ];
    for (view, max_statements, expect_posts) in views {
        let mut counts = Vec::new();
        let mut shown = Vec::new();
        for workspace in [small, large] {
            take_queries(&log);
            let response = app
                .get(format!("/w/{workspace}/publishing?network=linkedin&{view}"))
                .acting_as(&owner)
                .await;
            let (switches, queries): (Vec<String>, Vec<String>) = take_queries(&log)
                .into_iter()
                .partition(|sql| sql.contains("\"feature_switches\""));
            assert_eq!(switches.len(), 2, "{view}: the route guard and the menu each read once");
            let total = queries.len();
            let auth_locks = queries.iter().filter(|sql| sql.contains("FOR SHARE OF w,m")).count();
            assert_eq!(
                auth_locks, 1,
                "{view}: expected 1 authorize_read lock, got {auth_locks}"
            );
            assert!(
                total <= max_statements,
                "{view}: expected <= {max_statements} statements, got {total}:\n{queries:#?}"
            );
            if view == "view=preferences" {
                assert!(
                    queries.iter().all(|sql| !sql.contains("posts_need_images")),
                    "preferences must skip the unused transfer blocker query"
                );
                assert!(
                    queries
                        .iter()
                        .any(|sql| sql.contains("social_transfer_requests") && sql.contains("LIMIT")),
                    "preferences must bound social_transfer_requests with LIMIT"
                );
                assert!(
                    queries
                        .iter()
                        .any(|sql| sql.contains("social_account_share_requests") && sql.contains("LIMIT")),
                    "preferences must bound social_account_share_requests with LIMIT"
                );
            } else {
                assert!(
                    queries.iter().all(|sql| !sql.contains("social_transfer_requests")),
                    "{view}: must skip transfer::overview"
                );
                assert!(
                    queries.iter().all(|sql| !sql.contains("social_account_share_requests")),
                    "{view}: must skip account_shares::list"
                );
                let ranked_scans = queries.iter().filter(|sql| sql.contains("WITH ranked AS")).count();
                if view.starts_with("view=month") {
                    assert_eq!(
                        ranked_scans, 1,
                        "{view}: expected 1 calendar CTE pass, got {ranked_scans}"
                    );
                }
            }
            counts.push(total);
            let inertia = response.assert_inertia();
            shown.push(inertia.prop("posts").expect("posts").as_array().expect("posts").len());
            if view != "view=preferences" {
                assert_eq!(inertia.prop("accountShares"), Some(&json!([])));
            }
        }
        if expect_posts {
            // Otherwise a query per post would run the same number of times in both workspaces.
            assert!(
                shown[0] > 0 && shown[0] < shown[1],
                "{view}: the workspaces show different nonzero numbers of posts, got {shown:?}"
            );
        }
        assert_eq!(
            counts[0], counts[1],
            "{view}: {} and {} posts run the same statements",
            shown[0], shown[1]
        );
        println!("{view}: {} statements for {shown:?} posts", counts[0]);
    }

    // Calendar partial reload (matching useCalendarPeriod.ts) runs <= 4 SQL statements in 1 tx.
    let calendar_url =
        format!("/w/{large}/publishing?network=linkedin&view=month&from=1999990000&to=2003000000&zone=UTC");
    let page = app.get(&calendar_url).acting_as(&owner).await.assert_inertia();
    let inertia_version = page.page().version.clone();
    take_queries(&log);
    let partial = page
        .reload_only(&[
            "posts",
            "calendar",
            "postCounts",
            "heldSlots",
            "nextCursor",
            "prevCursor",
        ])
        .await;
    let partial_queries = take_queries(&log);
    let handler_sql: Vec<&String> = partial_queries.iter().filter(|sql| is_handler_sql(sql)).collect();
    let tx_count = partial_queries.iter().filter(|sql| is_transaction_start(sql)).count();
    assert_eq!(
        tx_count, 1,
        "calendar partial reload must use 1 transaction: {partial_queries:#?}"
    );
    assert!(
        handler_sql.len() <= 4,
        "calendar partial reload expected <= 4 handler SQL statements, got {}:\n{handler_sql:#?}",
        handler_sql.len()
    );
    assert!(
        partial_queries
            .iter()
            .all(|sql| !sql.contains("social_posting_schedules")
                && !sql.contains("social_transfer_requests")
                && !sql.contains("social_account_share_requests")),
        "calendar partial reload must skip schedule, transfer, and share queries: {partial_queries:#?}"
    );
    let partial_days = partial
        .prop("calendar")
        .expect("calendar")
        .get("days")
        .and_then(|v| v.as_array())
        .expect("calendar.days");
    assert!(!partial_days.is_empty(), "calendar partial reload returns day totals");
    assert!(
        partial_days.iter().any(|day| day["total"].as_i64().unwrap_or(0) > 3),
        "calendar.days preserves exact per-day totals above MONTH_PER_DAY (3)"
    );
    println!(
        "calendar partial reload: {} handler SQL statements ({} total) in {} transaction",
        handler_sql.len(),
        partial_queries.len(),
        tx_count
    );

    // Partial reload that skips laravel_adapter::list must still enforce 404 for non-members.
    let denied = app
        .get(&calendar_url)
        .header("X-Inertia", "true")
        .header("X-Inertia-Version", &inertia_version)
        .header("X-Inertia-Partial-Component", "social/Publishing")
        .header(
            "X-Inertia-Partial-Data",
            "posts,calendar,postCounts,heldSlots,nextCursor,prevCursor",
        )
        .acting_as(&outsider)
        .await;
    assert_eq!(denied.status(), StatusCode::NOT_FOUND);

    // EXPLAIN (ANALYZE, BUFFERS) on the single-pass calendar query confirms 1 ranked CTE scan
    // and identical day totals across week and month windows.
    let plan = db::transaction(async move |tx| {
        let rows = tx
            .query(
                "EXPLAIN (ANALYZE, BUFFERS)
                 WITH ranked AS (
                     SELECT d.post_id, l.day,
                            row_number() OVER (PARTITION BY l.day ORDER BY d.due_at, d.post_id) AS rank,
                            count(*) OVER (PARTITION BY l.day) AS total
                     FROM publications d
                     CROSS JOIN LATERAL (SELECT visibility, created_by FROM posts WHERE id=d.post_id OFFSET 0) p
                     CROSS JOIN LATERAL (SELECT to_char(to_timestamp(d.due_at) AT TIME ZONE $6, 'YYYY-MM-DD') AS day) l
                     WHERE d.workspace_id=$1 AND d.network=$3 AND d.due_at IS NOT NULL AND d.state<>'cancelled'
                       AND d.due_at>=$4 AND d.due_at<$5 AND (p.visibility='workspace' OR p.created_by=$2)
                 )
                 SELECT p.id, p.network, p.revision, p.body, d.state, d.due_at, d.zone,
                        r.day AS calendar_day, r.total AS calendar_total
                 FROM ranked r JOIN posts p ON p.id=r.post_id JOIN publications d ON d.post_id=r.post_id
                 JOIN users u ON u.id=p.created_by
                 WHERE r.rank<=$7 ORDER BY d.due_at, d.post_id",
            )
            .bind(large)
            .bind(owner.id)
            .bind("linkedin")
            .bind(1999990000i64)
            .bind(2003000000i64)
            .bind("UTC")
            .bind(3i64)
            .select()
            .await?;
        rows.iter()
            .map(|row| row.try_get::<String>("QUERY PLAN"))
            .collect::<laravel::Result<Vec<String>>>()
    })
    .await?;
    let plan_text = plan.join("\n");
    assert!(
        plan_text.contains("WindowAgg"),
        "expected single-pass WindowAgg plan:\n{plan_text}"
    );
    println!("EXPLAIN (ANALYZE, BUFFERS) CALENDAR_POSTS:\n{plan_text}");

    // Week and month windows covering the same 7-day range report identical day totals.
    let week_from = 2000000000i64;
    let week_to = week_from + 7 * 86_400;
    let week_res = app
        .get(format!(
            "/w/{large}/publishing?network=linkedin&view=week&from={week_from}&to={week_to}&zone=UTC"
        ))
        .acting_as(&owner)
        .await;
    let month_res = app
        .get(format!(
            "/w/{large}/publishing?network=linkedin&view=month&from={week_from}&to={week_to}&zone=UTC"
        ))
        .acting_as(&owner)
        .await;
    assert_eq!(
        week_res.assert_inertia().prop("calendar"),
        month_res.assert_inertia().prop("calendar"),
        "week and month views must produce identical Calendar.days totals for the same window"
    );
    Ok(())
}
