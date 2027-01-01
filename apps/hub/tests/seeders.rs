//! The local seed runs end to end and fills every area of the shared studio: Social posts in each
//! state without accounts, the ideas board, a newsletter with sent history that nothing dispatches
//! again, and grouped, clicked short links.

use app::{models::User, seeders};
use laravel::{
    db::{self, col},
    testing::prelude::*,
};
use serde_json::Value;

#[laravel::test]
async fn the_local_seed_registers_a_team_that_shares_a_studio(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let studio = db::table("workspaces")
        .filter(col("name").eq("Seed studio"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("the seeded studio");
    for (email, role) in [("owner@example.test", "owner"), ("member@example.test", "member")] {
        let user = db::table("users")
            .filter(col("email").eq(email))
            .filter(col("email_verified_at").is_not_null())
            .value::<uuid::Uuid>("id")
            .await?
            .expect("a verified seeded user");
        app.assert_database_has(
            "workspace_memberships",
            json!({"workspace_id":studio,"user_id":user,"role":role}),
        )
        .await;
    }
    Ok(())
}

async fn count(sql: &str, studio: uuid::Uuid) -> laravel::Result<i64> {
    let sql = sql.to_owned();
    db::transaction(async move |tx| {
        Ok(tx
            .query(db::AssertSqlSafe(sql))
            .bind(studio)
            .scalar::<i64>()
            .await?
            .unwrap_or_default())
    })
    .await
}

#[laravel::test]
async fn the_social_seed_fills_every_list_of_the_studio(app: Application) -> laravel::Result<()> {
    app.seed(seeders::social).await;

    let studio = db::table("workspaces")
        .filter(col("name").eq("Seed studio"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("the seeded studio");
    let now = laravel::now().timestamp().as_second();
    let states = |state: &str| format!("SELECT count(*) FROM publications WHERE workspace_id=$1 AND state='{state}'");
    assert_eq!(count(&states("draft"), studio).await?, 7);
    assert_eq!(count(&states("scheduled"), studio).await?, 11);
    assert_eq!(count(&states("published"), studio).await?, 7);
    assert_eq!(count(&states("failed"), studio).await?, 2);
    assert_eq!(count(&states("uncertain"), studio).await?, 1);

    let pending =
        format!("SELECT count(*) FROM publications WHERE workspace_id=$1 AND state='scheduled' AND due_at>{now}");
    assert_eq!(count(&pending, studio).await?, 11, "every queued post is still ahead");
    let this_week = format!("{pending} AND due_at<{}", now + 7 * 86_400);
    assert!(count(&this_week, studio).await? >= 6, "the coming week is busy");
    let this_month = format!("{pending} AND due_at<{}", now + 31 * 86_400);
    assert_eq!(
        count(&this_month, studio).await?,
        11,
        "the month view holds the whole queue"
    );
    let sent = format!(
        "SELECT count(*) FROM publications WHERE workspace_id=$1 AND state IN ('published','failed','uncertain') AND due_at<{now}"
    );
    assert_eq!(count(&sent, studio).await?, 10, "sent and stuck posts are in the past");
    assert_eq!(
        count("SELECT count(*) FROM publications WHERE workspace_id=$1 AND state IN ('failed','uncertain') AND error IS NULL", studio).await?,
        0,
        "every post needing attention says why"
    );

    for network in ["linkedin", "threads"] {
        for state in ["draft", "scheduled", "published", "failed"] {
            let sql = format!(
                "SELECT count(*) FROM publications WHERE workspace_id=$1 AND network='{network}' AND state='{state}'"
            );
            assert!(count(&sql, studio).await? >= 1, "{network} has a {state} post");
        }
    }
    let member = "(SELECT id FROM users WHERE email='member@example.test')";
    let by_member = format!("SELECT count(*) FROM posts WHERE workspace_id=$1 AND created_by={member}");
    assert!(
        count(&by_member, studio).await? >= 8,
        "the member wrote part of the plan"
    );
    let private = format!("{by_member} AND visibility='private'");
    assert_eq!(count(&private, studio).await?, 1, "the member keeps one private draft");
    assert_eq!(
        count(
            "SELECT count(*) FROM posts WHERE workspace_id=$1 AND visibility='private'",
            studio
        )
        .await?,
        3
    );
    assert_eq!(
        count(
            "SELECT count(*) FROM publications WHERE workspace_id=$1 AND account_id IS NOT NULL",
            studio
        )
        .await?,
        0,
        "no account is connected by the seed"
    );
    assert_eq!(
        count("SELECT count(*) FROM social_accounts WHERE workspace_id=$1", studio).await?,
        0
    );

    let owner = db::table("users")
        .filter(col("email").eq("owner@example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("the owner");
    let user = app::models::User::find(owner).await?.expect("the owner");
    for network in ["linkedin", "threads"] {
        for (view, prop) in [
            ("drafts", "drafts"),
            ("queue", "queue"),
            ("published", "published"),
            ("attention", "attention"),
        ] {
            let response = app
                .get(format!("/w/{studio}/publishing?network={network}&view={view}"))
                .acting_as(&user)
                .await;
            let counts = response
                .assert_inertia()
                .prop("postCounts")
                .expect("postCounts")
                .clone();
            assert!(
                counts[prop].as_i64().unwrap_or_default() >= 1,
                "{network} {view}: {counts}"
            );
        }
    }
    Ok(())
}

async fn user(email: &str) -> laravel::Result<User> {
    Ok(User::first_where(User::email.eq(email)).await?.expect("a seeded user"))
}

async fn board(app: &Application, user: &User, studio: uuid::Uuid) -> Value {
    app.get(format!("/w/{studio}/ideas"))
        .acting_as(user)
        .await
        .assert_inertia()
        .prop("board")
        .expect("board")
        .clone()
}

fn titles(board: &Value) -> Vec<String> {
    board["ideas"]
        .as_array()
        .expect("ideas")
        .iter()
        .map(|idea| idea["title"].as_str().expect("title").to_owned())
        .collect()
}

#[laravel::test]
async fn the_ideas_seed_fills_the_studio_board(app: Application) -> laravel::Result<()> {
    app.seed(seeders::ideas).await;

    let studio = db::table("workspaces")
        .filter(col("name").eq("Seed studio"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("the seeded studio");
    let owner = user("owner@example.test").await?;
    let member = user("member@example.test").await?;

    let ideas = || db::table("ideas").filter(col("workspace_id").eq(studio));
    assert_eq!(ideas().count().await?, 14);
    assert_eq!(ideas().filter(col("visibility").eq("private")).count().await?, 3);
    assert_eq!(ideas().filter(col("created_by").eq(owner.id)).count().await?, 7);
    assert_eq!(
        db::table("idea_tags")
            .filter(col("workspace_id").eq(studio))
            .count()
            .await?,
        6
    );
    assert_eq!(
        db::table("idea_tag_links")
            .filter(col("workspace_id").eq(studio))
            .count()
            .await?,
        18
    );
    assert_eq!(
        db::table("idea_templates")
            .filter(col("workspace_id").eq(studio))
            .count()
            .await?,
        3
    );

    let seen = board(&app, &owner, studio).await;
    assert_eq!(seen["groups"].as_array().expect("groups").len(), 4);
    assert!(
        seen["groups"]
            .as_array()
            .expect("groups")
            .iter()
            .any(|group| group["name"] == "Research")
    );
    let columns: std::collections::BTreeSet<_> = seen["ideas"]
        .as_array()
        .expect("ideas")
        .iter()
        .map(|idea| idea["groupId"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(columns.len(), 5, "every column and Unassigned holds ideas");

    let owners = titles(&seen);
    let members = titles(&board(&app, &member, studio).await);
    assert_eq!(owners.len(), 12);
    assert_eq!(members.len(), 13);
    assert!(owners.contains(&"Board update draft".to_owned()));
    assert!(!members.contains(&"Board update draft".to_owned()));
    assert!(members.contains(&"Salary negotiation notes".to_owned()));
    assert!(!owners.contains(&"Salary negotiation notes".to_owned()));
    Ok(())
}

#[laravel::test]
async fn the_newsletters_seed_fills_the_studio_publication(app: Application) -> laravel::Result<()> {
    app.seed(seeders::newsletters).await;

    let studio = db::table("workspaces")
        .filter(col("name").eq("Seed studio"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("the seeded studio");
    let publication = db::table("newsletter_publications")
        .filter(col("workspace_id").eq(studio))
        .filter(col("name").eq("Studio Notes"))
        .filter(col("language").eq("en"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("the seeded publication");

    let subscribers = db::table("newsletter_subscribers").filter(col("publication_id").eq(publication));
    assert_eq!(subscribers.clone().count().await?, 32);
    for (status, count) in [("subscribed", 22), ("pending", 5), ("unsubscribed", 5)] {
        assert_eq!(
            subscribers.clone().filter(col("status").eq(status)).count().await?,
            count,
            "{status}"
        );
    }
    assert_eq!(
        subscribers
            .clone()
            .filter(col("referred_by").is_not_null())
            .count()
            .await?,
        3
    );
    assert_eq!(
        subscribers.filter(col("workspace_id").ne(studio)).count().await?,
        0,
        "every subscriber stays in the studio"
    );

    let campaigns = db::table("newsletter_campaigns").filter(col("publication_id").eq(publication));
    assert_eq!(campaigns.clone().filter(col("state").eq("draft")).count().await?, 2);
    assert_eq!(
        campaigns
            .clone()
            .filter(col("state").eq("queued"))
            .filter(col("confirmed_at").is_not_null())
            .count()
            .await?,
        2
    );

    let deliveries = db::table("newsletter_deliveries").filter(col("publication_id").eq(publication));
    for (state, count) in [("sent", 47), ("failed", 1), ("suppressed", 1)] {
        assert_eq!(
            deliveries.clone().filter(col("state").eq(state)).count().await?,
            count,
            "{state}"
        );
    }
    assert_eq!(
        deliveries
            .filter(col("state").is_in(["pending", "sending", "uncertain"]))
            .count()
            .await?,
        0,
        "no delivery is left for the dispatcher or the reconciler"
    );
    assert_eq!(db::table("newsletter_confirmation_messages").count().await?, 0);
    assert_eq!(db::table("newsletter_domains").count().await?, 0);
    assert_eq!(db::table("newsletter_provider_accounts").count().await?, 0);
    assert_eq!(db::table("jobs").count().await?, 0);
    let newsletter_events = db::table("outbox_events")
        .filter(
            col("kind").like("newsletters.%")
                | db::raw!("payload->>'action' LIKE 'newsletter%'")
                | db::raw!("payload->>'action' LIKE 'subscriber%'"),
        )
        .count()
        .await?;
    assert_eq!(newsletter_events, 0, "the seed publishes no newsletter events");

    let owner = db::table("users")
        .filter(col("email").eq("owner@example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("the seeded owner");
    let owner = app::models::User::find(owner).await?.expect("owner model");
    app.get(format!("/w/{studio}/newsletters?tab=overview"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Newsletters")
        .equals("activePublication.name", "Studio Notes")
        .equals("analytics.subscribers", 32)
        .equals("analytics.activeSubscribers", 22)
        .equals("analytics.sent", 47)
        .equals("analytics.failed", 1)
        .equals("analytics.suppressed", 1)
        .equals("analytics.pending", 0)
        .equals("deliverability.bounced", 2);
    app.get(format!("/w/{studio}/newsletters?tab=issues"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("campaigns.data", 2)
        .equals(
            "campaigns.data.0.subject",
            "Issue #2: The week our scheduler double-posted",
        )
        .equals("campaigns.data.0.sent", 21)
        .equals("campaigns.data.1.sent", 26);
    app.get(format!("/w/{studio}/newsletters?tab=drafts"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("campaigns.data", 2);
    app.get(format!("/w/{studio}/newsletters?tab=segments"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("segments", 2)
        .equals("segments.0.name", "Active readers")
        .equals("segments.0.subscriberCount", 22)
        .equals("segments.1.subscriberCount", 6);
    Ok(())
}

#[laravel::test]
async fn the_links_seed_fills_the_studio_links_page(app: Application) -> laravel::Result<()> {
    app.seed(seeders::links).await;

    let studio = db::table("workspaces")
        .filter(col("name").eq("Seed studio"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("the seeded studio");
    let links = db::table("short_links").filter(col("workspace_id").eq(studio));
    assert_eq!(links.clone().count().await?, 13);
    assert_eq!(links.clone().filter(col("archived").eq(true)).count().await?, 1);
    assert_eq!(links.clone().filter(col("collection_id").is_null()).count().await?, 2);

    let now = laravel::now().timestamp().as_second();
    let oldest = links.clone().min::<i64>("created_at").await?.expect("a created_at");
    assert!(now - oldest <= 30 * 86_400 && now - oldest >= 28 * 86_400);
    assert_eq!(links.clone().filter(col("expires_at").lt(now)).count().await?, 1);

    let owner = db::table("users")
        .filter(col("email").eq("owner@example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("the seeded owner");
    let owner = app::models::User::find(owner).await?.expect("owner model");
    app.get(format!("/w/{studio}/links?view=collections"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Links")
        .has_count("links", 13)
        .has_count("collections", 3)
        .equals("collections.0.name", "Docs and guides")
        .equals("collections.0.linkCount", 4)
        .equals("links.0.slug", "launch-press-kit")
        .equals("analytics.totalLinks", 13)
        .equals("analytics.activeLinks", 11)
        .equals("analytics.archivedLinks", 1)
        .equals("analytics.totalClicks", 1098)
        .equals("topLinks.0.slug", "launch-waitlist");
    Ok(())
}
