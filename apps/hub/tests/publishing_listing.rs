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
        .equals("heldSlots", json!([first]))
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
    Ok(())
}
