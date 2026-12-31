//! The Social page reads a bounded window of posts: keyset pages of a list, the queue earliest
//! first, or a calendar window per local day, with exact counts over the whole workspace channel.

mod support;

use app::models::User;
use laravel::{
    db::{self, col, values},
    testing::prelude::*,
};
use serde_json::Value;
use support::create_workspace;

async fn add_member(workspace: uuid::Uuid, user: &User) -> laravel::Result<()> {
    db::table("workspace_memberships")
        .insert(values! { workspace_id: workspace, user_id: user.id, role: "member" })
        .await?;
    Ok(())
}

/// Inserts `count` LinkedIn posts by `author` in one statement, the way the previous release
/// writes them: the delivery row names only its post, and the trigger copies the tenant.
#[allow(clippy::too_many_arguments)]
async fn seed(
    workspace: uuid::Uuid,
    author: &User,
    key: &str,
    count: i64,
    idea: bool,
    state: &str,
    due: Option<(i64, i64)>,
    visibility: &str,
) -> laravel::Result<()> {
    let (key, state, visibility) = (key.to_owned(), state.to_owned(), visibility.to_owned());
    let author = author.id;
    db::transaction(async move |tx| {
        tx.query(
            "INSERT INTO posts(workspace_id,user_id,request_key,body,idea,network,visibility,created_by)
             SELECT $1,$2,$3||g,'Post '||$3||g,$4,'linkedin',$5,$2 FROM generate_series(1,$6) g",
        )
        .bind(workspace)
        .bind(author)
        .bind(&key)
        .bind(idea)
        .bind(&visibility)
        .bind(count)
        .statement()
        .await?;
        tx.query(
            "INSERT INTO publications(post_id,state,due_at,zone)
             SELECT id,$3,$4+$5*(row_number() OVER (ORDER BY id))::bigint,'UTC'
             FROM posts WHERE workspace_id=$1 AND request_key LIKE $2||'%'",
        )
        .bind(workspace)
        .bind(&key)
        .bind(&state)
        .bind(due.map(|(first, _)| first))
        .bind(due.map(|(_, step)| step).unwrap_or(0))
        .statement()
        .await?;
        Ok(())
    })
    .await
}

fn page(workspace: uuid::Uuid, query: &str) -> String {
    format!("/w/{workspace}/publishing?network=linkedin&{query}")
}

/// The page's posts and its next cursor.
async fn read(app: &Application, user: &User, url: String) -> (Vec<Value>, Value, Value) {
    let response = app.get(url).acting_as(user).await;
    let inertia = response.assert_inertia();
    let posts = inertia.prop("posts").expect("posts").as_array().expect("list").clone();
    let cursor = inertia.prop("nextCursor").expect("nextCursor").clone();
    let counts = inertia.prop("postCounts").expect("postCounts").clone();
    (posts, cursor, counts)
}

fn ids(posts: &[Value]) -> Vec<String> {
    posts
        .iter()
        .map(|post| post["id"].as_str().expect("id").to_owned())
        .collect()
}

#[laravel::test]
async fn a_list_pages_newest_first_by_keyset_and_counts_every_post(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Long list").await?;
    seed(workspace, &owner, "draft-", 106, false, "draft", None, "workspace").await?;
    seed(workspace, &owner, "idea-", 4, true, "draft", None, "workspace").await?;

    let (first, cursor, counts) = read(&app, &owner, page(workspace, "view=list")).await;
    assert_eq!(first.len(), 50);
    assert_eq!(counts["all"], 106);
    assert_eq!(counts["drafts"], 106);
    assert_eq!(counts["ideas"], 4);
    let cursor = cursor.as_str().expect("a second page").to_owned();
    let (second, cursor, _) = read(&app, &owner, page(workspace, &format!("view=list&after={cursor}"))).await;
    assert_eq!(second.len(), 50);
    let cursor = cursor.as_str().expect("a third page").to_owned();
    let (third, cursor, _) = read(&app, &owner, page(workspace, &format!("view=list&after={cursor}"))).await;
    assert_eq!(third.len(), 6);
    assert!(cursor.is_null(), "the last page has no cursor");

    let all: Vec<String> = [first, second, third].iter().flat_map(|posts| ids(posts)).collect();
    let mut sorted = all.clone();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    sorted.dedup();
    assert_eq!(all, sorted, "newest first, without repeats");
    assert_eq!(all.len(), 106);

    // The drafts list walks the same rows through the state index.
    let (drafts, cursor, _) = read(&app, &owner, page(workspace, "view=drafts")).await;
    assert_eq!(ids(&drafts), all[..50]);
    assert!(cursor.is_string());
    let (ideas, cursor, _) = read(&app, &owner, page(workspace, "view=ideas")).await;
    assert_eq!(ideas.len(), 4);
    assert!(cursor.is_null());

    for bad in ["after=not-a-uuid", "after=00000000-0000-4000-8000-000000000000"] {
        app.get(page(workspace, &format!("view=list&{bad}")))
            .acting_as(&owner)
            .await
            .assert_status(422);
    }
    Ok(())
}

#[laravel::test]
async fn counts_and_lists_never_cross_tenants_or_hidden_private_rows(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Ours").await?;
    let other = create_workspace(&app, &outsider, "Theirs").await?;
    add_member(workspace, &member).await?;
    seed(workspace, &owner, "shared-", 3, false, "draft", None, "workspace").await?;
    seed(workspace, &owner, "legacy-", 5, false, "failed", None, "private").await?;
    seed(other, &outsider, "foreign-", 7, false, "failed", None, "workspace").await?;

    let (posts, _, counts) = read(&app, &member, page(workspace, "view=list")).await;
    assert_eq!(posts.len(), 3);
    assert_eq!(counts["all"], 3);
    assert_eq!(
        counts["attention"], 0,
        "the owner's private rows stay out of the member's counts"
    );
    let (posts, _, counts) = read(&app, &owner, page(workspace, "view=attention")).await;
    assert_eq!(posts.len(), 5);
    assert_eq!(counts["attention"], 5, "and the other workspace's never count");

    // A cursor naming another tenant's post narrows the range and reveals nothing.
    let foreign = db::table("posts")
        .filter(col("workspace_id").eq(other))
        .order_by(col("id").desc())
        .value::<uuid::Uuid>("id")
        .await?
        .expect("foreign post");
    let (posts, _, _) = read(&app, &member, page(workspace, &format!("view=list&after={foreign}"))).await;
    assert!(
        posts
            .iter()
            .all(|post| post["body"].as_str().unwrap().starts_with("Post shared-"))
    );

    for view in ["list", "queue", "attention", "week&from=0&to=86400&zone=UTC"] {
        app.get(page(workspace, &format!("view={view}")))
            .acting_as(&outsider)
            .await
            .assert_not_found();
    }
    Ok(())
}

/// A page's post ids and the cursors of the pages after and before it.
async fn walk(app: &Application, user: &User, url: String) -> (Vec<String>, Option<String>, Option<String>) {
    let response = app.get(url).acting_as(user).await;
    let inertia = response.assert_inertia();
    let posts = ids(inertia.prop("posts").expect("posts").as_array().expect("list"));
    let cursor = |name| inertia.prop(name).expect(name).as_str().map(str::to_owned);
    (posts, cursor("nextCursor"), cursor("prevCursor"))
}

#[laravel::test]
async fn previous_pages_need_only_the_nearest_cursor(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Both ways").await?;
    seed(workspace, &owner, "draft-", 106, false, "draft", None, "workspace").await?;
    seed(workspace, &owner, "failed-", 30, false, "failed", None, "workspace").await?;
    seed(workspace, &owner, "unsure-", 30, false, "uncertain", None, "workspace").await?;
    let start = laravel::now().timestamp().as_second() + 3_600;
    seed(
        workspace,
        &owner,
        "pending-",
        55,
        false,
        "scheduled",
        Some((start, 60)),
        "workspace",
    )
    .await?;

    for view in ["drafts", "attention", "queue"] {
        let url = |query: &str| page(workspace, &format!("view={view}{query}"));
        let (first, next, prev) = walk(&app, &owner, url("")).await;
        assert!(prev.is_none(), "{view}: the first page has nothing before it");
        let (second, _, back) = walk(&app, &owner, url(&format!("&after={}", next.expect("a second page")))).await;
        assert_eq!(first.len(), 50, "{view}");
        assert!(!second.is_empty(), "{view}");
        // Previous names only the nearest row, and lands on the true first page.
        let (again, again_next, none) =
            walk(&app, &owner, url(&format!("&before={}", back.expect("a way back")))).await;
        assert_eq!(again, first, "{view}: back to the first page");
        assert!(none.is_none(), "{view}: and nothing before it");
        assert!(again_next.is_some(), "{view}");
    }

    // Three pages of drafts: stepping back from the third shows the second, which still has a
    // way back, then the first.
    let (_, next, _) = walk(&app, &owner, page(workspace, "view=drafts")).await;
    let (second, next, _) = walk(
        &app,
        &owner,
        page(workspace, &format!("view=drafts&after={}", next.unwrap())),
    )
    .await;
    let (third, last, back) = walk(
        &app,
        &owner,
        page(workspace, &format!("view=drafts&after={}", next.unwrap())),
    )
    .await;
    assert_eq!(third.len(), 6);
    assert!(last.is_none());
    let (middle, forward, back) = walk(
        &app,
        &owner,
        page(workspace, &format!("view=drafts&before={}", back.unwrap())),
    )
    .await;
    assert_eq!(middle, second);
    assert_eq!(forward.as_deref(), second.last().map(String::as_str));
    assert!(back.is_some());

    // A link made before every older row was deleted shows the last page instead of nothing.
    let oldest = third.last().unwrap().clone();
    let (tail, none, back) = walk(&app, &owner, page(workspace, &format!("view=drafts&after={oldest}"))).await;
    assert_eq!(tail.len(), 50);
    assert_eq!(tail.last(), third.get(4), "the rows just newer than the cursor");
    assert!(none.is_none());
    assert!(back.is_some());

    for bad in [
        format!("after={oldest}&before={oldest}"),
        "before=not-a-uuid".to_owned(),
        "before=00000000-0000-4000-8000-000000000000".to_owned(),
    ] {
        app.get(page(workspace, &format!("view=drafts&{bad}")))
            .acting_as(&owner)
            .await
            .assert_status(422);
    }
    app.get(page(workspace, "view=queue&before=12_x"))
        .acting_as(&owner)
        .await
        .assert_status(422);
    Ok(())
}

#[laravel::test]
async fn the_queue_pages_earliest_first(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Queue").await?;
    let start = laravel::now().timestamp().as_second() + 3_600;
    seed(
        workspace,
        &owner,
        "pending-",
        55,
        false,
        "scheduled",
        Some((start, 60)),
        "workspace",
    )
    .await?;
    seed(
        workspace,
        &owner,
        "sent-",
        3,
        false,
        "published",
        Some((start - 86_400, 60)),
        "workspace",
    )
    .await?;

    let (first, cursor, counts) = read(&app, &owner, page(workspace, "view=queue")).await;
    assert_eq!(counts["queue"], 55);
    assert_eq!(first.len(), 50);
    let due: Vec<i64> = first.iter().map(|post| post["due_at"].as_i64().unwrap()).collect();
    assert!(due.windows(2).all(|pair| pair[0] < pair[1]), "earliest first");
    assert_eq!(due[0], start + 60);
    let cursor = cursor.as_str().expect("a second page").to_owned();
    let (second, cursor, _) = read(&app, &owner, page(workspace, &format!("view=queue&after={cursor}"))).await;
    assert_eq!(second.len(), 5);
    assert!(cursor.is_null());
    assert!(second[0]["due_at"].as_i64().unwrap() > due[49]);

    for bad in ["after=12", "after=x_y", "after=12_not-a-uuid"] {
        app.get(page(workspace, &format!("view=queue&{bad}")))
            .acting_as(&owner)
            .await
            .assert_status(422);
    }
    Ok(())
}

#[laravel::test]
async fn a_calendar_window_lists_a_few_posts_per_local_day_with_exact_totals(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Calendar").await?;
    // Madrid moves to summer time at 01:00 UTC on 2027-03-28.
    let march_27_local_noon = 1_806_145_200; // 2027-03-27T11:00:00Z
    seed(
        workspace,
        &owner,
        "dense-",
        10,
        false,
        "scheduled",
        Some((march_27_local_noon, 60)),
        "workspace",
    )
    .await?;
    // 2027-03-27T23:30Z is 00:30 on the 28th in Madrid (winter time).
    seed(
        workspace,
        &owner,
        "midnight-",
        1,
        false,
        "published",
        Some((1_806_190_200, 0)),
        "workspace",
    )
    .await?;
    // 2027-03-28T22:30Z is 00:30 on the 29th in Madrid (summer time).
    seed(
        workspace,
        &owner,
        "after-dst-",
        1,
        false,
        "scheduled",
        Some((1_806_273_000, 0)),
        "workspace",
    )
    .await?;
    seed(
        workspace,
        &owner,
        "cancelled-",
        2,
        false,
        "cancelled",
        Some((march_27_local_noon, 60)),
        "workspace",
    )
    .await?;
    seed(
        workspace,
        &owner,
        "dated-idea-",
        2,
        true,
        "draft",
        Some((march_27_local_noon, 60)),
        "workspace",
    )
    .await?;
    seed(workspace, &owner, "undated-", 3, false, "draft", None, "workspace").await?;

    let window = "from=1806015600&to=1806616800&zone=Europe/Madrid"; // Mar 26 00:00 – Apr 2 00:00 local
    let month = app
        .get(page(workspace, &format!("view=month&{window}")))
        .acting_as(&owner)
        .await;
    let inertia = month.assert_inertia();
    let days = inertia.prop("calendar").expect("calendar")["days"].clone();
    assert_eq!(
        days,
        json!([
            {"day":"2027-03-27","total":10},
            {"day":"2027-03-28","total":1},
            {"day":"2027-03-29","total":1}
        ])
    );
    assert_eq!(inertia.prop("calendar").expect("calendar")["undated"], 3);
    let posts = inertia.prop("posts").expect("posts").as_array().expect("list").clone();
    let dense = posts
        .iter()
        .filter(|post| post["body"].as_str().unwrap().starts_with("Post dense-"));
    assert_eq!(dense.count(), 3, "a month cell lists three posts of a dense day");
    let undated = posts.iter().filter(|post| post["due_at"].is_null()).count();
    assert_eq!(undated, 3);
    assert!(
        posts
            .iter()
            .all(|post| post["state"] != "cancelled" && post["idea"] == false)
    );

    let (week, _, _) = read(&app, &owner, page(workspace, &format!("view=week&{window}"))).await;
    let dense = week
        .iter()
        .filter(|post| post["body"].as_str().unwrap().starts_with("Post dense-"));
    assert_eq!(dense.count(), 10, "a week column lists more of the day");

    // Without a window yet, a calendar view reads only the counts.
    let (posts, _, counts) = read(&app, &owner, page(workspace, "view=week")).await;
    assert!(posts.is_empty());
    assert_eq!(counts["scheduled"], 11);

    for bad in [
        "from=bad",
        "to=",
        "zone=",
        "to=9223372036854775808",
        "from=-9223372036854775808&to=9223372036854775807&zone=UTC",
        "from=1806015600&zone=Europe/Madrid",
        "from=1806015600&to=1806616800&zone=Mars/Olympus",
        "from=1806015600&to=1806015600&zone=UTC",
        "from=1806015600&to=1810000000&zone=UTC",
    ] {
        app.get(page(workspace, &format!("view=month&{bad}")))
            .acting_as(&owner)
            .await
            .assert_status(422);
    }
    Ok(())
}

#[laravel::test]
async fn held_slots_are_the_slots_queue_would_skip(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Held").await?;
    app.post(format!("/w/{workspace}/publishing/connect?network=linkedin"))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(format!("/w/{workspace}/publishing/schedule?network=linkedin"))
        .acting_as(&owner)
        .form([
            ("time_zone", "UTC"),
            ("enabled", "true"),
            ("slots[0][weekday]", "7"),
            ("slots[0][local_time]", "09:00"),
        ])
        .await
        .assert_redirect();
    let response = app.get(page(workspace, "view=queue")).acting_as(&owner).await;
    let inertia = response.assert_inertia();
    assert_eq!(inertia.prop("heldSlots").expect("heldSlots"), &json!([]));
    let first = inertia.prop("upcomingSlots").expect("slots")[0].as_i64().expect("slot");

    app.post(format!("/w/{workspace}/publishing/posts?network=linkedin"))
        .acting_as(&owner)
        .json(json!({"request_key":"held","action":"queue","body":"Held","expected_delivery_target":"simulated"}))
        .await
        .assert_ok();
    app.get(page(workspace, "view=queue"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("heldSlots.0.at", json!(first))
        .equals("postCounts.queue", 1);
    Ok(())
}

#[laravel::test]
async fn a_delivery_keeps_its_posts_tenant(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Tenant").await?;
    let other = create_workspace(&app, &owner, "Other tenant").await?;
    seed(workspace, &owner, "kept-", 1, false, "draft", None, "workspace").await?;
    app.assert_database_has("publications", json!({"workspace_id":workspace,"network":"linkedin"}))
        .await;
    for (column, value) in [("workspace_id", json!(other)), ("network", json!("threads"))] {
        let moved: laravel::Result<()> = db::transaction(async move |tx| {
            let sql = if column == "network" {
                "UPDATE publications SET network=$1::text WHERE workspace_id IS NOT NULL"
            } else {
                "UPDATE publications SET workspace_id=$1::text::uuid WHERE workspace_id IS NOT NULL"
            };
            tx.query(sql).bind(value.as_str().unwrap()).statement().await?;
            Ok(())
        })
        .await;
        assert!(moved.is_err(), "{column} cannot drift from the post");
    }
    // A pending delivery without a time would break the queue cursor, so it cannot exist.
    for state in ["scheduled", "queued", "publishing"] {
        let undated: laravel::Result<()> = db::transaction(async move |tx| {
            tx.query("UPDATE publications SET state=$2, due_at=NULL WHERE workspace_id=$1")
                .bind(workspace)
                .bind(state)
                .statement()
                .await?;
            Ok(())
        })
        .await;
        assert!(undated.is_err(), "a {state} delivery needs a time");
    }
    Ok(())
}

#[laravel::test]
async fn malformed_or_extreme_calendar_bounds_are_rejected(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Bounds").await?;
    for bad in [
        "from=bad&to=86400&zone=UTC",
        "from=0&to=1.5&zone=UTC",
        "from=&to=86400&zone=UTC",
        "from=0x10&to=86400&zone=UTC",
        "zone=UTC",
        "to=86400",
        "from=-9223372036854775808&to=9223372036854775807&zone=UTC",
        "from=9223372036854775806&to=9223372036854775807&zone=UTC",
        "from=-9223372036854775808&to=-9223372036854775807&zone=UTC",
        "from=86400&to=0&zone=UTC",
        "from=0&to=3801601&zone=UTC",
        "from=0&to=86400&zone=",
        "from=0&to=86400&zone=Etc/Nowhere",
    ] {
        for view in ["week", "month"] {
            app.get(page(workspace, &format!("view={view}&{bad}")))
                .acting_as(&owner)
                .await
                .assert_status(422);
        }
    }
    // The narrowest and the widest window a month can ask for are both fine.
    for good in ["from=0&to=1&zone=UTC", "from=0&to=3801600&zone=America/Sao_Paulo"] {
        app.get(page(workspace, &format!("view=month&{good}")))
            .acting_as(&owner)
            .await
            .assert_ok();
    }
    // A week lists 50 posts a day, so it may not ask for a month-wide window: 9 days at most.
    for good in ["from=0&to=604800&zone=UTC", "from=0&to=777600&zone=America/Sao_Paulo"] {
        app.get(page(workspace, &format!("view=week&{good}")))
            .acting_as(&owner)
            .await
            .assert_ok();
    }
    for bad in ["from=0&to=777601&zone=UTC", "from=0&to=3801600&zone=UTC"] {
        app.get(page(workspace, &format!("view=week&{bad}")))
            .acting_as(&owner)
            .await
            .assert_status(422);
    }
    Ok(())
}

async fn connect_with_schedule(app: &Application, workspace: uuid::Uuid, user: &User) -> uuid::Uuid {
    app.post(format!("/w/{workspace}/publishing/connect?network=linkedin"))
        .acting_as(user)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(format!("/w/{workspace}/publishing/schedule?network=linkedin"))
        .acting_as(user)
        .form([
            ("time_zone", "UTC"),
            ("enabled", "true"),
            ("slots[0][weekday]", "1"),
            ("slots[0][local_time]", "09:00"),
            ("slots[1][weekday]", "3"),
            ("slots[1][local_time]", "09:00"),
            ("slots[2][weekday]", "6"),
            ("slots[2][local_time]", "09:00"),
        ])
        .await
        .assert_redirect();
    db::table("social_accounts")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("connected_by").eq(user.id))
        .value::<uuid::Uuid>("id")
        .await
        .expect("query")
        .expect("an account")
}

/// Pending posts by `author` at `due`, sent through `account` (or legacy, with no account).
async fn hold(workspace: uuid::Uuid, author: &User, key: &str, count: i64, due: i64, account: Option<uuid::Uuid>) {
    seed(
        workspace,
        author,
        key,
        count,
        false,
        "scheduled",
        Some((due, 0)),
        "workspace",
    )
    .await
    .expect("seed");
    db::transaction(async move |tx| {
        tx.query("UPDATE publications d SET account_id=$3 FROM posts p WHERE p.id=d.post_id AND p.workspace_id=$1 AND p.request_key LIKE $2||'%'")
            .bind(workspace)
            .bind(key.to_owned())
            .bind(account)
            .statement()
            .await?;
        Ok(())
    })
    .await
    .expect("bind account");
}

async fn held(app: &Application, workspace: uuid::Uuid, user: &User) -> (Vec<i64>, Value) {
    let response = app.get(page(workspace, "view=queue")).acting_as(user).await;
    let inertia = response.assert_inertia();
    let slots = inertia
        .prop("upcomingSlots")
        .expect("slots")
        .as_array()
        .expect("slots")
        .iter()
        .map(|slot| slot.as_i64().unwrap())
        .collect();
    (slots, inertia.prop("heldSlots").expect("heldSlots").clone())
}

#[laravel::test]
async fn a_slot_is_one_hold_with_its_count_and_only_its_own_account_counts(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Holds").await?;
    add_member(workspace, &member).await?;
    let account = connect_with_schedule(&app, workspace, &owner).await;
    let other = connect_with_schedule(&app, workspace, &member).await;
    let (slots, before) = held(&app, workspace, &owner).await;
    assert_eq!(before, json!([]));
    let (first, second, third) = (slots[0], slots[1], slots[2]);

    // Two posts on the owner's account share the first slot; 200 share the third.
    hold(workspace, &owner, "twin-", 2, first, Some(account)).await;
    hold(workspace, &owner, "dense-", 200, third, Some(account)).await;
    // The member's own account at the same instant, a time between slots, and posts far beyond
    // the horizon are not the owner's slots.
    hold(workspace, &member, "elsewhere-", 1, first, Some(other)).await;
    hold(workspace, &owner, "between-", 1, first + 60, Some(account)).await;
    hold(workspace, &owner, "far-", 300, first + 400 * 86_400, Some(account)).await;
    // A legacy post queued before accounts existed still holds its author's slot.
    hold(workspace, &owner, "legacy-", 1, second, None).await;
    db::transaction(async move |tx| {
        tx.query("UPDATE publications d SET subject=a.provider_account_id FROM social_accounts a, posts p WHERE a.id=$1 AND p.id=d.post_id AND p.request_key LIKE 'legacy-%'")
            .bind(account)
            .statement()
            .await?;
        Ok(())
    })
    .await?;

    // One row per held slot, however many posts share it. Only a lone holder is named, because
    // only then can editing that post free the slot.
    let (_, holds) = held(&app, workspace, &owner).await;
    let legacy = db::table("posts")
        .filter(col("request_key").eq("legacy-1"))
        .value::<uuid::Uuid>("id")
        .await?;
    assert_eq!(
        holds,
        json!([
            {"at": first, "count": 2, "post": null},
            {"at": second, "count": 1, "post": legacy},
            {"at": third, "count": 200, "post": null},
        ])
    );

    // The member's page shows only the member's queue.
    let (_, theirs) = held(&app, workspace, &member).await;
    assert_eq!(theirs, json!([{"at": first, "count": 1, "post": theirs[0]["post"]}]));

    // Queue skips every held slot, the shared ones included.
    app.post(format!("/w/{workspace}/publishing/posts?network=linkedin"))
        .acting_as(&owner)
        .json(json!({"request_key":"next","action":"queue","body":"Next","expected_delivery_target":"simulated"}))
        .await
        .assert_ok();
    let next = db::table("posts")
        .filter(col("request_key").eq("next"))
        .value::<uuid::Uuid>("id")
        .await?;
    app.assert_database_has("publications", json!({"post_id":next,"due_at":slots[3]}))
        .await;
    Ok(())
}

#[laravel::test]
async fn a_delivery_cannot_name_another_tenants_account(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Home").await?;
    let foreign = create_workspace(&app, &owner, "Foreign").await?;
    let account = connect_with_schedule(&app, workspace, &owner).await;
    let (slots, _) = held(&app, workspace, &owner).await;

    // A post of another workspace that names this workspace's account is refused outright, so its
    // time can never show up as a hold here.
    seed(
        foreign,
        &owner,
        "foreign-",
        1,
        false,
        "scheduled",
        Some((slots[0], 0)),
        "workspace",
    )
    .await?;
    let named: laravel::Result<()> = db::transaction(async move |tx| {
        tx.query("UPDATE publications SET account_id=$2 WHERE workspace_id=$1")
            .bind(foreign)
            .bind(account)
            .statement()
            .await?;
        Ok(())
    })
    .await;
    assert!(named.is_err(), "the account belongs to another workspace");
    let (_, holds) = held(&app, workspace, &owner).await;
    assert_eq!(holds, json!([]));

    // Disconnecting still clears only the account reference of the account's own deliveries.
    hold(workspace, &owner, "mine-", 1, slots[0], Some(account)).await;
    db::table("social_accounts")
        .filter(col("id").eq(account))
        .delete()
        .await?;
    app.assert_database_has(
        "publications",
        json!({"workspace_id": workspace, "network": "linkedin", "account_id": null}),
    )
    .await;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn seed_network(
    workspace: uuid::Uuid,
    author: &User,
    network: &str,
    key: &str,
    count: i64,
    idea: bool,
    state: &str,
    due: Option<(i64, i64)>,
    visibility: &str,
) -> laravel::Result<()> {
    let (network, key, state, visibility) = (
        network.to_owned(),
        key.to_owned(),
        state.to_owned(),
        visibility.to_owned(),
    );
    let author = author.id;
    db::transaction(async move |tx| {
        tx.query(
            "INSERT INTO posts(workspace_id,user_id,request_key,body,idea,network,visibility,created_by)
             SELECT $1,$2,$3||g,'Post '||$3||g,$4,$7,$5,$2 FROM generate_series(1,$6) g",
        )
        .bind(workspace)
        .bind(author)
        .bind(&key)
        .bind(idea)
        .bind(&visibility)
        .bind(count)
        .bind(&network)
        .statement()
        .await?;
        tx.query(
            "INSERT INTO publications(post_id,state,due_at,zone)
             SELECT id,$3,$4+$5*(row_number() OVER (ORDER BY id))::bigint,'UTC'
             FROM posts WHERE workspace_id=$1 AND request_key LIKE $2||'%'",
        )
        .bind(workspace)
        .bind(&key)
        .bind(&state)
        .bind(due.map(|(first, _)| first))
        .bind(due.map(|(_, step)| step).unwrap_or(0))
        .statement()
        .await?;
        Ok(())
    })
    .await
}

#[laravel::test]
async fn all_channels_filter_merges_networks_across_list_queue_calendar_and_counts(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "All Channels").await?;
    add_member(workspace, &member).await?;

    // Seed drafts and ideas across both networks, plus a private row that members must not see.
    seed_network(
        workspace,
        &owner,
        "linkedin",
        "li-draft-",
        30,
        false,
        "draft",
        None,
        "workspace",
    )
    .await?;
    seed_network(
        workspace,
        &owner,
        "threads",
        "th-draft-",
        30,
        false,
        "draft",
        None,
        "workspace",
    )
    .await?;
    seed_network(
        workspace,
        &owner,
        "threads",
        "th-idea-",
        2,
        true,
        "draft",
        None,
        "workspace",
    )
    .await?;
    seed_network(
        workspace, &owner, "linkedin", "li-priv-", 3, false, "failed", None, "private",
    )
    .await?;

    let base = laravel::now().timestamp().as_second() + 7_200;
    seed_network(
        workspace,
        &owner,
        "linkedin",
        "li-sched-",
        2,
        false,
        "scheduled",
        Some((base, 3_600)),
        "workspace",
    )
    .await?;
    seed_network(
        workspace,
        &owner,
        "threads",
        "th-sched-",
        2,
        false,
        "scheduled",
        Some((base + 1_800, 3_600)),
        "workspace",
    )
    .await?;

    // List view merges both networks and paginates cleanly with keyset cursors.
    let all_url = |q: &str| format!("/w/{workspace}/publishing?network=all&{q}");
    let (first, cursor, counts) = read(&app, &owner, all_url("view=list")).await;
    assert_eq!(first.len(), 50);
    assert_eq!(counts["all"], 67);
    assert_eq!(counts["drafts"], 60);
    assert_eq!(counts["queue"], 4);
    assert_eq!(counts["ideas"], 2);
    assert_eq!(counts["attention"], 3);
    assert!(
        first
            .iter()
            .all(|p| matches!(p["network"].as_str(), Some("linkedin" | "threads")))
    );

    let cursor = cursor.as_str().expect("second page cursor").to_owned();
    let (second, next_cursor, _) = read(&app, &owner, all_url(&format!("view=list&after={cursor}"))).await;
    assert_eq!(second.len(), 17);
    assert!(next_cursor.is_null());

    // Queue view orders across networks by due_at ascending.
    let (queue, _, _) = read(&app, &owner, all_url("view=queue")).await;
    assert_eq!(queue.len(), 4);
    let queue_networks: Vec<&str> = queue.iter().map(|p| p["network"].as_str().unwrap()).collect();
    assert_eq!(queue_networks, vec!["linkedin", "threads", "linkedin", "threads"]);

    // Week view returns scheduled posts from both networks inside the requested window.
    let from = base - 3_600;
    let to = base + 86_400;
    let response = app
        .get(all_url(&format!("view=week&from={from}&to={to}&zone=UTC")))
        .acting_as(&owner)
        .await;
    let inertia = response.assert_inertia();
    let week_posts = inertia.prop("posts").unwrap().as_array().unwrap();
    let scheduled_in_week: Vec<&Value> = week_posts.iter().filter(|p| !p["due_at"].is_null()).collect();
    assert_eq!(scheduled_in_week.len(), 4);
    assert!(scheduled_in_week.iter().any(|p| p["network"] == "linkedin"));
    assert!(scheduled_in_week.iter().any(|p| p["network"] == "threads"));

    // Month view aggregates calendarDays across both networks.
    let month_response = app
        .get(all_url(&format!("view=month&from={from}&to={to}&zone=UTC")))
        .acting_as(&owner)
        .await;
    let month_inertia = month_response.assert_inertia();
    let total_month_count: i64 = month_inertia.prop("calendar").unwrap()["days"]
        .as_array()
        .unwrap()
        .iter()
        .map(|day| day["total"].as_i64().unwrap())
        .sum();
    assert_eq!(total_month_count, 4);

    // Member sees workspace-visible rows across both networks, never the owner's private rows.
    let (_, _, member_counts) = read(&app, &member, all_url("view=list")).await;
    assert_eq!(member_counts["all"], 64);
    assert_eq!(member_counts["attention"], 0);
    Ok(())
}
