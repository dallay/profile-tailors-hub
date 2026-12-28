//! Steps 2 and 3 of `docs/architecture/social-ownership-and-accounts.md`: Social rows carry a
//! visibility and their author. New posts and images are shared with the workspace; connections
//! and posting schedules stay private, and so does every row written the old way.

mod support;

use app::models::User;
use laravel::{
    db::{self, col, values},
    http::client::Attachment,
    testing::prelude::*,
};
use support::create_workspace;

/// Per Social table: its name, its row count, and the rows written today that carry the expected
/// visibility and are attributed to their author (`created_by`, `updated_by`).
const SOCIAL_TABLES: [(&str, &str, &str); 4] = [
    (
        "posts",
        "SELECT count(*) FROM posts",
        "SELECT count(*) FROM posts WHERE visibility='workspace' AND created_by=user_id AND updated_by=user_id",
    ),
    (
        "media_files",
        "SELECT count(*) FROM media_files",
        "SELECT count(*) FROM media_files WHERE visibility='workspace' AND created_by=user_id AND updated_by=user_id",
    ),
    (
        "social_connections",
        "SELECT count(*) FROM social_connections",
        "SELECT count(*) FROM social_connections
         WHERE visibility='private' AND created_by=user_id AND updated_by=user_id",
    ),
    (
        "social_posting_schedules",
        "SELECT count(*) FROM social_posting_schedules",
        "SELECT count(*) FROM social_posting_schedules
         WHERE visibility='private' AND created_by=user_id AND updated_by=user_id",
    ),
];

const ROLLBACK: &str = include_str!("../database/rollbacks/social_visibility.sql");
const LEDGER_SIZE: &str = "SELECT count(*) FROM migrations";
const RECORDED: &str = "SELECT count(*) FROM migrations WHERE migration='2026_12_23_000000_social_visibility'";
/// The step-2 rollback is meant only for before step 3. Inside the abandoned transaction, forget
/// step 3 and every later step, and make every row private again, so the step-2 rollback can still be exercised.
const BEFORE_STEP_THREE: [&str; 3] = [
    "DELETE FROM migrations WHERE migration>'2026_12_23_000000_social_visibility'",
    "UPDATE posts SET visibility='private'",
    "UPDATE media_files SET visibility='private'",
];

async fn forget_step_three(tx: &mut db::Transaction<'_>) -> laravel::Result<()> {
    for sql in BEFORE_STEP_THREE {
        tx.query(sql).statement().await?;
    }
    Ok(())
}

/// Runs `change` and then the rollback in one transaction that is abandoned either way, and
/// returns the rollback's error.
async fn refused_rollback(change: &'static str) -> String {
    let outcome = db::transaction(async move |tx| {
        forget_step_three(tx).await?;
        tx.query(change).statement().await?;
        tx.query(ROLLBACK).statement().await?;
        Err::<(), _>(laravel::Error::msg("the rollback ran"))
    })
    .await;
    let error = outcome.expect_err("abandoned").to_string();
    // The driver appends the statement, which quotes every message; keep only the database's.
    error.split(" (Connection:").next().unwrap_or_default().to_owned()
}

fn png() -> Vec<u8> {
    let mut buffer = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(2, 2)
        .write_to(&mut buffer, image::ImageFormat::Png)
        .unwrap();
    buffer.into_inner()
}

/// Writes one row of every kind as `user`: a post edited once, an image, a connection and a
/// posting schedule.
async fn write_everything(app: &Application, user: &User, workspace: uuid::Uuid, key: &str) -> laravel::Result<()> {
    let root = format!("/w/{workspace}/publishing");
    app.post(format!("{root}/posts"))
        .acting_as(user)
        .json(json!({"request_key":key,"action":"save","body":"First"}))
        .await
        .assert_ok();
    let post = db::table("posts").filter(col("request_key").eq(key));
    let id = post.clone().value::<uuid::Uuid>("id").await?.expect("post");
    let revision = post.value::<i64>("revision").await?.expect("revision");
    app.post(format!("{root}/posts"))
        .acting_as(user)
        .json(json!({"action":"save","id":id,"revision":revision,"body":"Edited"}))
        .await
        .assert_ok();
    app.post(format!("/w/{workspace}/media"))
        .acting_as(user)
        .attach("image", Attachment::from_data(png(), format!("{key}.png")))
        .await
        .assert_ok();
    app.post(format!("{root}/connect"))
        .acting_as(user)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(format!("{root}/schedule"))
        .acting_as(user)
        .header("X-Inertia", "true")
        .form([
            ("time_zone", "UTC"),
            ("enabled", "true"),
            ("slots[0][weekday]", "1"),
            ("slots[0][local_time]", "09:00"),
        ])
        .await
        .assert_redirect();
    Ok(())
}

async fn count(sql: &'static str) -> laravel::Result<i64> {
    db::transaction(async move |tx| Ok(tx.query(sql).scalar::<i64>().await?.unwrap_or(0))).await
}

#[laravel::test]
async fn new_posts_and_images_are_shared_and_every_row_is_attributed(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let neighbour = User::factory().create().await?;
    let team = create_workspace(&app, &owner, "Visibility team").await?;
    let other = create_workspace(&app, &neighbour, "Visibility neighbour").await?;
    db::table("workspace_memberships")
        .insert(values! { workspace_id: team, user_id: member.id, role: "member" })
        .await?;
    write_everything(&app, &owner, team, "owner-row").await?;
    write_everything(&app, &member, team, "member-row").await?;
    write_everything(&app, &neighbour, other, "neighbour-row").await?;

    for (table, total, attributed) in SOCIAL_TABLES {
        assert_eq!(count(total).await?, 3, "{table}: one row per author");
        assert_eq!(
            count(attributed).await?,
            3,
            "{table}: expected visibility and attributed to its author"
        );
    }

    // Both members of the team see both shared posts and images; the neighbour sees only theirs.
    for (user, workspace, seen) in [(&owner, team, 2), (&member, team, 2), (&neighbour, other, 1)] {
        app.get(format!("/w/{workspace}/publishing"))
            .acting_as(user)
            .await
            .assert_inertia()
            .has_count("posts", seen);
        let response = app.get(format!("/w/{workspace}/media")).acting_as(user).await;
        response.assert_ok();
        assert_eq!(response.json()["files"].as_array().expect("media page").len(), seen);
    }
    Ok(())
}

#[laravel::test]
async fn rows_written_the_old_way_are_private_and_keep_their_author(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Written before the columns").await?;
    let user = owner.id;
    // The statements the code used before this step, so reverting the code alone stays safe.
    db::transaction(async move |tx| {
        tx.query("INSERT INTO posts(workspace_id,user_id,body,request_key,network) VALUES($1,$2,'Old',$3,'linkedin')")
            .bind(workspace)
            .bind(user)
            .bind("old-shape")
            .statement()
            .await?;
        tx.query(
            "INSERT INTO social_connections(workspace_id,user_id,driver,subject,credential,expires_at,network,delivery_target)
             VALUES($1,$2,'simulated','demo','sealed',1,'linkedin','simulated')",
        )
        .bind(workspace)
        .bind(user)
        .statement()
        .await?;
        tx.query(
            "INSERT INTO social_posting_schedules(workspace_id,user_id,network,enabled,time_zone)
             VALUES($1,$2,'linkedin',true,'UTC')",
        )
        .bind(workspace)
        .bind(user)
        .statement()
        .await?;
        Ok(())
    })
    .await?;
    // Old code never sets updated_by, so those rows have no editor until the next edit.
    for sql in [
        "SELECT count(*) FROM posts WHERE visibility='private' AND created_by=user_id AND updated_by IS NULL",
        "SELECT count(*) FROM social_connections
         WHERE visibility='private' AND created_by=user_id AND updated_by IS NULL",
        "SELECT count(*) FROM social_posting_schedules
         WHERE visibility='private' AND created_by=user_id AND updated_by IS NULL",
    ] {
        assert_eq!(count(sql).await?, 1, "{sql}");
    }
    Ok(())
}

#[laravel::test]
async fn visibility_accepts_only_private_or_workspace(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Visibility values").await?;
    app.post(format!("/w/{workspace}/publishing/posts"))
        .acting_as(&owner)
        .json(json!({"request_key":"checked","action":"save","body":"Checked"}))
        .await
        .assert_ok();
    let rejected = db::transaction(async |tx| {
        tx.query("UPDATE posts SET visibility='public'").statement().await?;
        Ok(())
    })
    .await;
    assert!(rejected.is_err(), "an unknown visibility is refused by the database");
    app.assert_database_has("posts", json!({"request_key":"checked","visibility":"workspace"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn the_rollback_drops_the_columns_and_keeps_every_row(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Rolled back").await?;
    write_everything(&app, &owner, workspace, "kept-row").await?;
    let user = owner.id;

    // Run the rollback inside a transaction that is then abandoned, so the database other tests
    // use keeps the columns.
    let outcome = db::transaction(async move |tx| {
        forget_step_three(tx).await?;
        let ledger = tx.query(LEDGER_SIZE).scalar::<i64>().await?.unwrap_or(0);
        tx.query(ROLLBACK).statement().await?;
        let after = tx.query(LEDGER_SIZE).scalar::<i64>().await?.unwrap_or(0);
        assert_eq!(after, ledger - 1, "exactly one ledger row removed");
        let recorded = tx.query(RECORDED).scalar::<i64>().await?;
        assert_eq!(recorded, Some(0), "so the next deploy applies the migration again");
        for (table, total, _) in SOCIAL_TABLES {
            let left = tx
                .query(
                    "SELECT count(*) FROM information_schema.columns
                     WHERE table_name=$1 AND column_name IN ('visibility','created_by','updated_by')",
                )
                .bind(table)
                .scalar::<i64>()
                .await?;
            assert_eq!(left, Some(0), "{table}: columns dropped");
            let rows = tx.query(total).scalar::<i64>().await?;
            assert_eq!(rows, Some(1), "{table}: rows kept");
        }
        // The old code's insert still works after the rollback.
        tx.query("INSERT INTO posts(workspace_id,user_id,body,request_key,network) VALUES($1,$2,'',$3,'linkedin')")
            .bind(workspace)
            .bind(user)
            .bind("after-rollback")
            .statement()
            .await?;
        Err::<(), _>(laravel::Error::msg("abandon the rollback"))
    })
    .await;
    let error = outcome.expect_err("the rollback transaction is abandoned").to_string();
    assert!(error.contains("abandon the rollback"), "{error}");
    app.assert_database_has("posts", json!({"request_key":"kept-row","visibility":"workspace"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn the_rollback_refuses_once_a_row_is_shared(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Shared before rollback").await?;
    write_everything(&app, &owner, workspace, "shared-row").await?;
    let error = refused_rollback("UPDATE posts SET visibility='workspace'").await;
    assert!(error.contains("rows are shared"), "{error}");
    Ok(())
}

#[laravel::test]
async fn the_rollback_refuses_once_step_three_ran(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Rolled forward").await?;
    write_everything(&app, &owner, workspace, "rolled-forward").await?;
    let outcome = db::transaction(async |tx| {
        tx.query(ROLLBACK).statement().await?;
        Err::<(), _>(laravel::Error::msg("the rollback ran"))
    })
    .await;
    let error = outcome.expect_err("refused").to_string();
    assert!(error.contains("later migration"), "{error}");
    Ok(())
}

#[laravel::test]
async fn the_rollback_refuses_once_a_later_migration_ran(_app: Application) -> laravel::Result<()> {
    let error =
        refused_rollback("INSERT INTO migrations(migration,batch) VALUES('2026_12_24_000000_later_step',999)").await;
    assert!(error.contains("later migration"), "{error}");
    Ok(())
}

#[laravel::test]
async fn the_rollback_refuses_when_the_migration_is_not_recorded(_app: Application) -> laravel::Result<()> {
    let error = refused_rollback("DELETE FROM migrations WHERE migration='2026_12_23_000000_social_visibility'").await;
    assert!(error.contains("not recorded"), "{error}");
    Ok(())
}
