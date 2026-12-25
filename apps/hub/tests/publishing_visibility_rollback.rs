//! The step-2 visibility rollback against real concurrent sessions. Each test opens its own
//! PostgreSQL sessions to the test database, outside the application's pool, and waits on what
//! the database reports (`pg_stat_activity`, `pg_locks`) rather than on timing. The rollback
//! always runs inside a transaction that is rolled back afterwards, so it never changes the
//! schema the other tests use.
//!
//! Nothing here writes through the application: each test runs in a transaction that is never
//! committed, so its rows would be invisible to these sessions and its locks would keep the
//! rollback busy. The one fixture row is committed by a session and removed again. Every test
//! ends the rollback's session first, even when an assertion fails, so a rollback that hangs or
//! keeps its locks can't block the cleanup or the next test.

use laravel::{db, testing::prelude::*};
use std::time::Duration;
use tokio_postgres::{Client, NoTls};

const ROLLBACK: &str = include_str!("../database/rollbacks/social_visibility.sql");
/// The rollback is meant only for before step 3, which every test database has applied. The
/// rollback's own transaction forgets step 3 and every later step, so these tests still exercise
/// the step-2 rollback.
const BEFORE_STEP_THREE: &str = "BEGIN; DELETE FROM migrations WHERE migration > '2026_12_23_000000_social_visibility'";
const LEDGER: &str = "SELECT string_agg(migration || ':' || batch, ',' ORDER BY migration) FROM migrations";
const SOCIAL_LOCKS: &str = "SELECT count(*) FROM pg_locks l JOIN pg_class c ON c.oid = l.relation
     WHERE l.pid = $1
       AND c.relname IN ('posts', 'media_files', 'social_connections', 'social_posting_schedules')";
const FIXTURE: &str = "
    WITH owner AS (
        INSERT INTO users(name, email, password)
        VALUES ('Rollback fixture', 'rollback-fixture@example.test', 'unused') RETURNING id
    ), workspace AS (
        INSERT INTO workspaces(name) VALUES ('Rollback fixture') RETURNING id
    ), membership AS (
        INSERT INTO workspace_memberships(workspace_id, user_id, role)
        SELECT workspace.id, owner.id, 'owner' FROM workspace, owner RETURNING workspace_id, user_id
    )
    INSERT INTO posts(workspace_id, user_id, body, request_key, network)
    SELECT workspace_id, user_id, 'Private draft', 'rollback-fixture', 'linkedin' FROM membership";
const REMOVE_FIXTURE: &str = "
    DELETE FROM workspaces WHERE name = 'Rollback fixture';
    DELETE FROM users WHERE email = 'rollback-fixture@example.test';";

fn failure(error: impl std::fmt::Display) -> laravel::Error {
    laravel::Error::msg(error.to_string())
}

fn ensure(holds: bool, message: impl Into<String>) -> laravel::Result<()> {
    if holds {
        Ok(())
    } else {
        Err(laravel::Error::msg(message.into()))
    }
}

/// A session of its own on this test's database.
async fn session(app: &Application) -> laravel::Result<Client> {
    let database = db::query!("SELECT current_database()")
        .scalar::<String>()
        .await?
        .expect("current database");
    let urls = app.config().section::<app::config::services::TestDatabaseUrls>();
    let url = session_url(urls, &database)?;
    let (client, connection) = tokio_postgres::connect(url.as_str(), NoTls).await.map_err(failure)?;
    tokio::spawn(async move {
        let _ = connection.await;
    });
    Ok(client)
}

/// The test database on the connection's source server. The harness numbers its copies on the
/// source, never on a separate write endpoint such as `DB_WRITE_URL`.
fn session_url(urls: &app::config::services::TestDatabaseUrls, database: &str) -> laravel::Result<url::Url> {
    let source = urls
        .database_url
        .as_ref()
        .ok_or_else(|| laravel::Error::msg("test database URL is missing"))?;
    let mut url = url::Url::parse(source).map_err(failure)?;
    url.set_path(&format!("/{database}"));
    Ok(url)
}

#[test]
fn sessions_connect_to_the_source_server_not_the_write_endpoint() {
    let urls = app::config::services::TestDatabaseUrls {
        database_url: Some("postgres://source@source.invalid:5432/hub_test".to_owned()),
        write_url: Some("postgres://writer@write.invalid:6543/hub_test".to_owned()),
    };
    let url = session_url(&urls, "hub_test_3").expect("a source URL");
    assert_eq!(url.host_str(), Some("source.invalid"));
    assert_eq!(url.port(), Some(5432));
    assert_eq!(url.path(), "/hub_test_3");

    let write_only = app::config::services::TestDatabaseUrls {
        database_url: None,
        write_url: urls.write_url.clone(),
    };
    let missing = session_url(&write_only, "hub_test_3").expect_err("no source URL");
    assert_eq!(missing.to_string(), "test database URL is missing");
}

async fn run(client: &Client, sql: &str) -> laravel::Result<()> {
    client.batch_execute(sql).await.map_err(failure)
}

async fn count(client: &Client, sql: &str) -> laravel::Result<i64> {
    Ok(client.query_one(sql, &[]).await.map_err(failure)?.get(0))
}

async fn ledger(client: &Client) -> laravel::Result<String> {
    Ok(client.query_one(LEDGER, &[]).await.map_err(failure)?.get(0))
}

async fn has_visibility(client: &Client) -> laravel::Result<bool> {
    let columns = count(
        client,
        "SELECT count(*) FROM information_schema.columns
         WHERE column_name = 'visibility'
           AND table_name IN ('posts', 'media_files', 'social_connections', 'social_posting_schedules')",
    )
    .await?;
    Ok(columns == 4)
}

/// The rollback, running in its own session and transaction.
struct Rollback {
    pid: i32,
    task: tokio::task::JoinHandle<Result<(), String>>,
}

impl Rollback {
    async fn start(session: Client) -> laravel::Result<Self> {
        let pid = session
            .query_one("SELECT pg_backend_pid()", &[])
            .await
            .map_err(failure)?
            .get(0);
        let task = tokio::spawn(async move {
            let outcome = match session.batch_execute(BEFORE_STEP_THREE).await {
                Ok(()) => session.batch_execute(ROLLBACK).await,
                Err(error) => Err(error),
            };
            let outcome = outcome.map_err(|error| {
                error
                    .as_db_error()
                    .map_or_else(|| error.to_string(), |db| db.message().to_owned())
            });
            // Abandon the transaction so a rollback that ran changes nothing.
            let _ = session.batch_execute("ROLLBACK").await;
            outcome
        });
        Ok(Self { pid, task })
    }

    /// Waits for the rollback to end, and returns the database's message if it refused.
    async fn outcome(&mut self) -> laravel::Result<Result<(), String>> {
        tokio::time::timeout(Duration::from_secs(30), &mut self.task)
            .await
            .map_err(|_| laravel::Error::msg("the rollback did not end"))?
            .map_err(failure)
    }

    async fn locks(&self, observer: &Client) -> laravel::Result<i64> {
        Ok(observer
            .query_one(SOCIAL_LOCKS, &[&self.pid])
            .await
            .map_err(failure)?
            .get(0))
    }

    /// Waits until the rollback is between two attempts at its Social locks, holding none of them.
    /// An attempt can start between two samples and hold some tables for a moment, so a count
    /// only counts when the rollback was asleep both before and after it; a count above zero
    /// means keep polling, and only the deadline ends the wait with a failure.
    async fn retrying(&self, observer: &Client) -> laravel::Result<()> {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        let mut last = None;
        loop {
            let before = self.wait_event(observer).await?;
            if before.as_deref() == Some("PgSleep") {
                let held = self.locks(observer).await?;
                let after = self.wait_event(observer).await?;
                if after.as_deref() == Some("PgSleep") {
                    if held == 0 {
                        return Ok(());
                    }
                    last = Some(held);
                }
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(laravel::Error::msg(match last {
                    Some(held) => format!("the retrying rollback holds {held} Social tables"),
                    None => format!("the rollback never retried its Social locks (wait event {before:?})"),
                }));
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    async fn wait_event(&self, observer: &Client) -> laravel::Result<Option<String>> {
        Ok(observer
            .query_one("SELECT wait_event FROM pg_stat_activity WHERE pid = $1", &[&self.pid])
            .await
            .map_err(failure)?
            .get(0))
    }

    /// Ends the rollback's session, whatever state it is in.
    async fn end(self, observer: &Client) {
        let _ = observer
            .query_one("SELECT pg_terminate_backend($1)", &[&self.pid])
            .await;
        self.task.abort();
    }
}

#[laravel::test]
async fn a_row_shared_while_the_rollback_waits_makes_it_refuse(app: Application) -> laravel::Result<()> {
    let writer = session(&app).await?;
    let observer = session(&app).await?;
    run(&writer, REMOVE_FIXTURE).await?;
    run(&writer, FIXTURE).await?;
    let before = ledger(&observer).await?;
    let mut rollback = None;
    let outcome = share_while_waiting(&app, &writer, &observer, &mut rollback).await;
    if let Some(rollback) = rollback {
        rollback.end(&observer).await;
    }
    let _ = writer.batch_execute("ROLLBACK").await;
    run(&writer, REMOVE_FIXTURE).await?;
    outcome?;
    ensure(ledger(&observer).await? == before, "the migration ledger changed")
}

async fn share_while_waiting(
    app: &Application,
    writer: &Client,
    observer: &Client,
    slot: &mut Option<Rollback>,
) -> laravel::Result<()> {
    run(writer, "BEGIN").await?;
    run(
        writer,
        "UPDATE posts SET visibility = 'workspace' WHERE request_key = 'rollback-fixture'",
    )
    .await?;
    let rollback = slot.insert(Rollback::start(session(app).await?).await?);
    rollback.retrying(observer).await?;
    run(writer, "COMMIT").await?;

    match rollback.outcome().await? {
        Ok(()) => {
            return Err(laravel::Error::msg(
                "the rollback ran over a row shared while it waited",
            ));
        }
        Err(refusal) => ensure(refusal.contains("some rows are shared"), refusal)?,
    }
    ensure(has_visibility(observer).await?, "the visibility columns are gone")?;
    let shared = count(
        observer,
        "SELECT count(*) FROM posts WHERE request_key = 'rollback-fixture' AND visibility = 'workspace'",
    )
    .await?;
    ensure(shared == 1, "the shared row lost its visibility")
}

#[laravel::test]
async fn a_request_reading_schedules_then_posts_is_not_deadlocked(app: Application) -> laravel::Result<()> {
    let reader = session(&app).await?;
    let observer = session(&app).await?;
    // The order Author::read uses: the schedule first, then the posts.
    run(&reader, "BEGIN").await?;
    count(&reader, "SELECT count(*) FROM social_posting_schedules").await?;
    let mut rollback = Rollback::start(session(&app).await?).await?;

    let outcome = async {
        rollback.retrying(&observer).await?;
        tokio::time::timeout(Duration::from_secs(3), count(&reader, "SELECT count(*) FROM posts"))
            .await
            .map_err(|_| laravel::Error::msg("the reader waited on a lock the rollback held"))??;
        run(&reader, "COMMIT").await?;
        let ran = rollback.outcome().await?;
        ensure(
            ran.is_ok(),
            format!("with no shared rows the rollback goes ahead once the reader ends: {ran:?}"),
        )
    }
    .await;
    rollback.end(&observer).await;
    outcome?;
    ensure(
        has_visibility(&observer).await?,
        "the abandoned rollback changed the schema",
    )
}

#[laravel::test]
async fn a_table_that_stays_busy_makes_the_rollback_refuse_holding_nothing(app: Application) -> laravel::Result<()> {
    let holder = session(&app).await?;
    let observer = session(&app).await?;
    let before = ledger(&observer).await?;
    run(&holder, "BEGIN").await?;
    count(&holder, "SELECT count(*) FROM social_connections").await?;
    let mut rollback = Rollback::start(session(&app).await?).await?;

    let outcome = async {
        rollback.retrying(&observer).await?;
        let refusal = match rollback.outcome().await? {
            Ok(()) => return Err(laravel::Error::msg("the rollback ran while a table stayed busy")),
            Err(refusal) => refusal,
        };
        ensure(refusal.contains("Social tables stayed busy"), refusal)?;
        let held = rollback.locks(&observer).await?;
        ensure(held == 0, format!("the refused rollback holds {held} Social tables"))?;
        tokio::time::timeout(Duration::from_secs(3), count(&observer, "SELECT count(*) FROM posts"))
            .await
            .map_err(|_| laravel::Error::msg("posts stayed locked after the refusal"))??;
        Ok(())
    }
    .await;
    rollback.end(&observer).await;
    let _ = holder.batch_execute("COMMIT").await;
    outcome?;
    ensure(
        has_visibility(&observer).await?,
        "the refused rollback changed the schema",
    )?;
    ensure(ledger(&observer).await? == before, "the migration ledger changed")
}
