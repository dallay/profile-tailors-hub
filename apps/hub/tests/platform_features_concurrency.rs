//! Two administrators switch the same feature at once, over committed transactions on separate
//! connections, so the database and not the test's own transaction decides the order.

use app::{models::User, routes::web::urls};
use laravel::{
    db::{self, col, values},
    testing::prelude::*,
};

fn failure(error: impl std::fmt::Display) -> laravel::Error {
    laravel::Error::msg(error.to_string())
}

async fn connect(url: &str) -> laravel::Result<tokio_postgres::Client> {
    let (client, connection) = tokio_postgres::connect(url, tokio_postgres::NoTls)
        .await
        .map_err(failure)?;
    tokio::spawn(async move {
        let _ = connection.await;
    });
    Ok(client)
}

async fn administrator() -> laravel::Result<User> {
    let admin = User::factory().create().await?;
    db::table("platform_administrators")
        .insert(values! { user_id: admin.id })
        .await?;
    Ok(admin)
}

/// Runs on a database of its own, since nothing here is rolled back.
async fn race(url: String) -> laravel::Result<()> {
    let app = app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .replace_env(laravel::config::Env::default())
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("APP_KEY", "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="),
            ("BCRYPT_ROUNDS", "4"),
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", url.as_str()),
            ("DB_WRITE_URL", url.as_str()),
            ("DB_READ_HOSTS", url.as_str()),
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
    app.command("migrate --force").await.assert_successful();
    app.scope(async || {
        let (first, second) = (administrator().await?, administrator().await?);
        let owner = User::factory().create().await?;
        app.post(urls::create_workspace()?)
            .acting_as(&owner)
            .json(json!({"name": "Contested"}))
            .await
            .assert_ok();
        let workspace = db::table("workspaces")
            .filter(col("name").eq("Contested"))
            .value::<uuid::Uuid>("id")
            .await?
            .expect("workspace");

        for path in [
            "/platform/features/social".to_owned(),
            format!("/platform/workspaces/{workspace}/features/social"),
        ] {
            // Another session holds the key, so both requests are in flight before either can write.
            let mut blocker = connect(&url).await?;
            let held = blocker.transaction().await.map_err(failure)?;
            held.batch_execute("LOCK TABLE feature_switches IN SHARE MODE")
                .await
                .map_err(failure)?;
            let change = |admin: &User, state: &str| app.post(&path).acting_as(admin).json(json!({ "state": state }));
            let watcher = connect(&url).await?;
            let release = async {
                loop {
                    let waiting: i64 = watcher
                        .query_one(
                            "SELECT count(*) FROM pg_locks WHERE NOT granted
                               AND relation='feature_switches'::regclass",
                            &[],
                        )
                        .await
                        .map_err(failure)?
                        .get(0);
                    if waiting == 2 {
                        break;
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
                }
                held.commit().await.map_err(failure)
            };
            let (on, off, released) = tokio::time::timeout(std::time::Duration::from_secs(15), async {
                tokio::join!(change(&first, "enabled"), change(&second, "disabled"), release)
            })
            .await
            .map_err(failure)?;
            released?;
            on.assert_ok();
            off.assert_ok();
        }

        // One value each for everyone and for the workspace, and all four changes on record.
        app.assert_database_count("feature_switches", 2).await;
        app.assert_database_count("platform_audit", 4).await;
        Ok(())
    })
    .await
}

#[laravel::test]
async fn two_administrators_switching_at_once_leave_one_value(app: Application) -> laravel::Result<()> {
    let leased = db::query!("SELECT current_database()")
        .scalar::<String>()
        .await?
        .expect("test database");
    let settings = app.config().section::<app::config::services::TestDatabaseUrls>();
    let mut url = url::Url::parse(settings.database_url.as_ref().expect("test database URL")).map_err(failure)?;
    url.set_path(&format!("/{leased}"));
    let admin = connect(url.as_str()).await?;
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(failure)?;
    let name = format!("feature_race_{}", uuid::Uuid::from_bytes(bytes).simple());
    admin
        .batch_execute(&format!("CREATE DATABASE {name}"))
        .await
        .map_err(failure)?;
    url.set_path(&format!("/{name}"));

    // Spawned, so the database is dropped even when an assertion panics.
    let outcome = tokio::spawn(race(url.to_string())).await;
    admin
        .batch_execute(&format!("DROP DATABASE {name} WITH (FORCE)"))
        .await
        .map_err(failure)?;
    outcome.map_err(failure)?
}
