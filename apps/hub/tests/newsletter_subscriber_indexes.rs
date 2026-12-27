//! The subscriber read paths must retain their dedicated B-tree indexes on a migrated database.
use std::time::Duration;

use laravel::{db, db::Transaction, testing::prelude::*};
use tokio_postgres::{Client, NoTls, error::SqlState};

#[path = "../database/migrations/2026_12_30_010000_newsletter_subscriber_indexes.rs"]
mod subscriber_indexes_migration;

/// Every external test connection is bounded so a lock regression fails instead of hanging.
const SESSION_TIMEOUTS: &str = "SET lock_timeout='2s'; SET statement_timeout='20s'";
/// The pooled connections of the disposable app get the same bound through the URL.
const POOL_TIMEOUTS: &str = "-c lock_timeout=10s -c statement_timeout=20s";
/// Covers everything after the harness lease: admin connection, CREATE DATABASE, the disposable
/// app and the lock scenario. Cleanup has its own deadline and connection.
const RUNNER_DEADLINE: Duration = Duration::from_secs(120);
const CONNECT_DEADLINE: Duration = Duration::from_secs(10);
const CLEANUP_DEADLINE: Duration = Duration::from_secs(30);
/// Synthetic `application_name` labels identify each role in `pg_stat_activity`.
const LABEL: &str = "pt-index-lock";
const FIXTURE: &str = "
    WITH space AS (INSERT INTO workspaces(name) VALUES ('Index lock') RETURNING id),
    publication AS (
        INSERT INTO newsletter_publications(workspace_id,name,created_at,updated_at)
        SELECT id,'Index lock letter',1,1 FROM space RETURNING id,workspace_id
    )
    INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at)
    SELECT workspace_id,id,'index-lock@example.test','fixture',1 FROM publication RETURNING id::text";

fn failure(error: impl std::fmt::Display) -> laravel::Error {
    laravel::Error::msg(error.to_string())
}

async fn assert_email_index(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let email = tx
        .query("SELECT pg_get_indexdef(i.indexrelid,1,true) AS first_key FROM pg_index i JOIN pg_class c ON c.oid=i.indexrelid JOIN pg_am a ON a.oid=c.relam WHERE i.indexrelid=to_regclass('newsletter_subscribers_email_idx') AND i.indrelid='newsletter_subscribers'::regclass AND i.indisvalid AND i.indisready AND NOT i.indisunique AND i.indnatts=1 AND i.indnkeyatts=1 AND i.indpred IS NULL AND a.amname='btree'")
        .select_one()
        .await?
        .expect("a valid nonunique global email index");
    assert_eq!(email.try_get::<String>("first_key")?, "email");
    Ok(())
}

async fn assert_referrer_index(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let referrals = tx
        .query("SELECT pg_get_indexdef(i.indexrelid,1,true) AS first_key,pg_get_indexdef(i.indexrelid,2,true) AS second_key,pg_get_expr(i.indpred,i.indrelid) AS predicate FROM pg_index i JOIN pg_class c ON c.oid=i.indexrelid JOIN pg_am a ON a.oid=c.relam WHERE i.indexrelid=to_regclass('newsletter_subscribers_referrer_idx') AND i.indrelid='newsletter_subscribers'::regclass AND i.indisvalid AND i.indisready AND NOT i.indisunique AND i.indnatts=2 AND i.indnkeyatts=2 AND a.amname='btree'")
        .select_one()
        .await?
        .expect("a valid nonunique publication/referrer index");
    assert_eq!(referrals.try_get::<String>("first_key")?, "publication_id");
    assert_eq!(referrals.try_get::<String>("second_key")?, "referred_by");
    assert_eq!(referrals.try_get::<String>("predicate")?, "(referred_by IS NOT NULL)");
    Ok(())
}

#[laravel::test]
async fn global_suppression_has_a_dedicated_email_index(_app: Application) -> laravel::Result<()> {
    db::transaction(async move |tx| assert_email_index(tx).await).await
}

#[laravel::test]
async fn referral_counts_have_a_publication_referrer_index_without_status_write_amplification(
    _app: Application,
) -> laravel::Result<()> {
    db::transaction(async move |tx| assert_referrer_index(tx).await).await
}

/// A labelled, bounded external session: connection attempts, locks and statements all time out.
async fn session(url: &str, role: &str) -> laravel::Result<Client> {
    let mut url = url::Url::parse(url).map_err(failure)?;
    url.query_pairs_mut()
        .append_pair("application_name", &format!("{LABEL}-{role}"))
        .append_pair("connect_timeout", "5");
    let (client, connection) = tokio::time::timeout(CONNECT_DEADLINE, tokio_postgres::connect(url.as_str(), NoTls))
        .await
        .map_err(|_| failure(format!("{role} connection exceeded its deadline")))?
        .map_err(failure)?;
    tokio::spawn(async move {
        let _ = connection.await;
    });
    client.batch_execute(SESSION_TIMEOUTS).await.map_err(failure)?;
    Ok(client)
}

/// The two indexes and the count of every index on the table, as seen by a committed session.
async fn index_state(inspector: &Client) -> laravel::Result<(bool, bool, i64)> {
    let row = inspector
        .query_one(
            "SELECT to_regclass('newsletter_subscribers_email_idx') IS NOT NULL,
                    to_regclass('newsletter_subscribers_referrer_idx') IS NOT NULL,
                    (SELECT count(*) FROM pg_index WHERE indrelid='newsletter_subscribers'::regclass)",
            &[],
        )
        .await
        .map_err(failure)?;
    Ok((row.get(0), row.get(1), row.get(2)))
}

/// Run the real migration in a committed transaction of an app on the disposable database.
async fn migrate_once(app: &Application) -> laravel::Result<()> {
    app.scope(async || db::transaction(async move |tx| subscriber_indexes_migration::migrate(tx).await).await)
        .await
}

async fn lock_timeout_then_success(app: &Application, url: &str) -> laravel::Result<()> {
    app.command("migrate --force").await.assert_successful();
    let pooled = app
        .scope(async || {
            db::transaction(async move |tx| {
                let row = tx
                    .query("SELECT current_setting('application_name') AS label, current_setting('lock_timeout') AS lock, current_setting('statement_timeout') AS statement")
                    .select_one()
                    .await?
                    .expect("settings");
                Ok((
                    row.try_get::<String>("label")?,
                    row.try_get::<String>("lock")?,
                    row.try_get::<String>("statement")?,
                ))
            })
            .await
        })
        .await?;
    assert_eq!(
        pooled,
        (format!("{LABEL}-app"), "10s".to_owned(), "20s".to_owned()),
        "pooled connections are labelled and bounded"
    );

    let inspector = session(url, "inspector").await?;
    let blocker = session(url, "blocker").await?;
    let subscriber: String = inspector.query_one(FIXTURE, &[]).await.map_err(failure)?.get(0);
    // Committed pre-migration state: the table exists without the two indexes.
    inspector
        .batch_execute("DROP INDEX newsletter_subscribers_email_idx, newsletter_subscribers_referrer_idx")
        .await
        .map_err(failure)?;
    let (_, _, baseline) = index_state(&inspector).await?;
    assert_eq!(index_state(&inspector).await?, (false, false, baseline));

    // The blocker writes the committed subscriber row and keeps its transaction open.
    blocker.batch_execute("BEGIN").await.map_err(failure)?;
    let locked = blocker
        .execute(
            "UPDATE newsletter_subscribers SET email=email WHERE id=$1::text::uuid",
            &[&subscriber],
        )
        .await
        .map_err(failure)?;
    assert_eq!(locked, 1);

    // Barrier: prove the blocker holds the intended relation and row locks before migrating.
    let relation_lock: bool = inspector
        .query_one(
            "SELECT EXISTS (SELECT 1 FROM pg_locks l JOIN pg_stat_activity a ON a.pid=l.pid WHERE a.application_name=$1 AND a.datname=current_database() AND l.relation='newsletter_subscribers'::regclass AND l.mode='RowExclusiveLock' AND l.granted)",
            &[&format!("{LABEL}-blocker")],
        )
        .await
        .map_err(failure)?
        .get(0);
    assert!(
        relation_lock,
        "the blocker holds ROW EXCLUSIVE on newsletter_subscribers"
    );
    match inspector
        .batch_execute(&format!(
            "SELECT 1 FROM newsletter_subscribers WHERE id='{subscriber}' FOR UPDATE NOWAIT"
        ))
        .await
    {
        Err(error) if error.code() == Some(&SqlState::LOCK_NOT_AVAILABLE) => {}
        other => {
            return Err(failure(format!(
                "the blocker does not hold the subscriber row: {other:?}"
            )));
        }
    }

    let started = std::time::Instant::now();
    let blocked = migrate_once(app).await;
    // The migration's own 5s lock timeout must fire, well before the pool's 10s fallback.
    let waited = started.elapsed();
    assert!(
        waited >= Duration::from_secs(4) && waited < Duration::from_secs(8),
        "waited {waited:?}"
    );
    let error = blocked.expect_err("the held write blocks the index build");
    let code = match error.downcast_ref::<db::DatabaseError>() {
        Some(db::DatabaseError::Database(server)) => server.code.clone(),
        _ => None,
    };
    assert_eq!(
        code.as_deref(),
        Some(SqlState::LOCK_NOT_AVAILABLE.code()),
        "SQLSTATE 55P03 while the blocker is held: {error:?}"
    );
    assert_eq!(
        index_state(&inspector).await?,
        (false, false, baseline),
        "no partial index change"
    );

    blocker.batch_execute("ROLLBACK").await.map_err(failure)?;
    migrate_once(app).await?;
    assert_eq!(index_state(&inspector).await?, (true, true, baseline + 2));
    app.scope(async || {
        db::transaction(async move |tx| {
            assert_email_index(tx).await?;
            assert_referrer_index(tx).await
        })
        .await
    })
    .await
}

/// Create and migrate a disposable database, then run the lock scenario against it.
async fn run_disposable(base: String, name: String) -> laravel::Result<()> {
    let admin = session(&base, &admin_role(&name)).await?;
    admin
        .batch_execute(&format!("CREATE DATABASE {name}"))
        .await
        .map_err(failure)?;
    let mut url = url::Url::parse(&base).map_err(failure)?;
    url.set_path(&format!("/{name}"));
    let plain = url.to_string();
    url.query_pairs_mut()
        .append_pair("application_name", &format!("{LABEL}-app"))
        .append_pair("connect_timeout", "5")
        .append_pair("options", POOL_TIMEOUTS);
    let pooled = url.to_string();
    let disposable = app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .replace_env(laravel::config::Env::default())
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("APP_KEY", "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="),
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", pooled.as_str()),
            ("DB_WRITE_URL", pooled.as_str()),
            ("DB_READ_HOSTS", pooled.as_str()),
            ("LARAVEL_CLOUD", "false"),
            ("MAIL_MAILER", "log"),
            ("QUEUE_CONNECTION", "sync"),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("BROADCAST_CONNECTION", "discard"),
            ("FEATURE_STORE", "memory"),
            ("OTEL_SDK_DISABLED", "true"),
            ("PUBLISHING_DRIVER", "simulated"),
            ("THREADS_DRIVER", "simulated"),
            ("REGISTRATION_OPEN", "false"),
            ("SEARCH_ENGINE", "database"),
            ("SMS_SENDER", "log"),
            ("INERTIA_SSR", "false"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .create();
    lock_timeout_then_success(&disposable, &plain).await
}

/// Drop the disposable database through a new connection, independently bounded.
async fn drop_disposable(base: &str, name: &str) -> laravel::Result<()> {
    tokio::time::timeout(CLEANUP_DEADLINE, async {
        let cleanup = session(base, "cleanup").await?;
        // Aborting a client future does not necessarily stop a server-side CREATE DATABASE.
        // Quiesce only this randomly labelled fixture's admin, in the same leased database
        // and under the same test role. Never terminate by a shared prefix or user alone.
        let label = format!("{LABEL}-{}", admin_role(name));
        cleanup
            .query(
                "SELECT pg_terminate_backend(pid, 5000) FROM pg_stat_activity
             WHERE application_name=$1 AND datname=current_database() AND usename=current_user
               AND backend_type='client backend' AND pid<>pg_backend_pid()",
                &[&label],
            )
            .await
            .map_err(failure)?;
        let remaining: bool = cleanup
            .query_one(
                "SELECT EXISTS (SELECT 1 FROM pg_stat_activity WHERE application_name=$1
             AND datname=current_database() AND usename=current_user AND backend_type='client backend')",
                &[&label],
            )
            .await
            .map_err(failure)?
            .get(0);
        if remaining {
            return Err(failure("the fixture admin backend did not exit before cleanup"));
        }
        cleanup
            .batch_execute(&format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)"))
            .await
            .map_err(failure)
    })
    .await
    .map_err(|_| failure("dropping the disposable database exceeded its deadline"))?
}

/// A unique admin label binds cleanup to this fixture, not another parallel test.
fn admin_role(name: &str) -> String {
    format!("admin-{name}")
}

async fn disposable_identity(app: &Application) -> laravel::Result<(String, String)> {
    let leased = db::query!("SELECT current_database()")
        .scalar::<String>()
        .await?
        .expect("a database");
    let urls = app.config().section::<app::config::services::TestDatabaseUrls>();
    let source = urls
        .database_url
        .as_deref()
        .ok_or_else(|| failure("test database URL is missing"))?;
    let mut base = url::Url::parse(source).map_err(failure)?;
    base.set_path(&format!("/{leased}"));
    let base = base.to_string();
    let mut bytes = [0_u8; 8];
    getrandom::fill(&mut bytes).map_err(failure)?;
    let name = format!(
        "newsletter_index_lock_{}",
        bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
    );
    Ok((base, name))
}

/// Cross-session locks need committed rows, which the rollback-only harness transaction cannot
/// provide. Use a disposable database, migrated by a second app, and always drop it.
#[laravel::test]
async fn a_held_subscriber_write_times_the_migration_out_without_partial_indexes(
    app: Application,
) -> laravel::Result<()> {
    let (base, name) = disposable_identity(&app).await?;

    // A spawned task turns a panic into an error, and can be aborted when the deadline expires.
    let mut runner = tokio::spawn(run_disposable(base.clone(), name.clone()));
    let outcome = match tokio::time::timeout(RUNNER_DEADLINE, &mut runner).await {
        Ok(joined) => joined.map_err(failure).and_then(|result| result),
        Err(_) => {
            runner.abort();
            // Wait for the cancelled task to release its clients before cleanup.
            if tokio::time::timeout(CONNECT_DEADLINE, &mut runner).await.is_err() {
                Err(failure(
                    "the index lock test exceeded its runner and cancellation deadlines",
                ))
            } else {
                Err(failure("the index lock test exceeded its runner deadline"))
            }
        }
    };
    // Cleanup runs on success, failure, panic or deadline; FORCE ends any session left open.
    let cleanup = drop_disposable(&base, &name).await;
    match (outcome, cleanup) {
        (Err(error), Err(cleanup)) => Err(failure(format!("{error}; cleanup also failed: {cleanup}"))),
        (outcome, cleanup) => outcome.and(cleanup),
    }
}

/// Check that cleanup waits for the fixture's own server-side work, while preserving another
/// connection with a similar label. A sleeping statement models work outliving its client task.
#[laravel::test]
async fn cleanup_quiesces_only_the_owned_admin_backend(app: Application) -> laravel::Result<()> {
    let (base, name) = disposable_identity(&app).await?;
    let admin = session(&base, &admin_role(&name)).await?;
    let other = session(&base, &format!("{}-x", admin_role(&name))).await?;
    let label = format!("{LABEL}-{}", admin_role(&name));
    let scenario = async {
        admin.batch_execute(&format!("CREATE DATABASE {name}")).await.map_err(failure)?;
        let worker = tokio::spawn(async move { admin.simple_query("SELECT pg_sleep(20)").await });
        let ready = tokio::time::timeout(CONNECT_DEADLINE, async {
            loop {
                let active: bool = other.query_one(
                    "SELECT EXISTS (SELECT 1 FROM pg_stat_activity WHERE application_name=$1 AND datname=current_database() AND usename=current_user AND state='active')",
                    &[&label],
                ).await.map_err(failure)?.get(0);
                if active { return Ok::<(), laravel::Error>(()); }
                tokio::time::sleep(Duration::from_millis(25)).await;
            }
        }).await;
        worker.abort();
        let _ = tokio::time::timeout(CONNECT_DEADLINE, worker).await
            .map_err(|_| failure("the fixture admin task did not cancel"))?;
        ready.map_err(|_| failure("admin statement did not become active"))?
    }.await;
    let cleanup = drop_disposable(&base, &name).await;
    match (scenario, cleanup) {
        (Err(error), Err(cleanup)) => return Err(failure(format!("{error}; cleanup also failed: {cleanup}"))),
        (scenario, cleanup) => scenario.and(cleanup)?,
    }
    let row = other.query_one(
        "SELECT EXISTS (SELECT 1 FROM pg_stat_activity WHERE application_name=$1 AND datname=current_database() AND usename=current_user), EXISTS (SELECT 1 FROM pg_database WHERE datname=$2)",
        &[&label, &name],
    ).await.map_err(failure)?;
    assert!(
        !row.get::<_, bool>(0),
        "owned admin backend must have exited before cleanup returns"
    );
    assert!(!row.get::<_, bool>(1), "disposable database must be gone");
    // Querying through the other labelled session above also proves it was not terminated.
    Ok(())
}
