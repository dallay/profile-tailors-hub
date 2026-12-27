//! Exercise the real persistent queue boundary with a transport that cannot contact a provider.
use std::sync::{Arc, Mutex};

use app::models::User;
use app::routes::web::urls;
use laravel::{
    config::mail::MailerConfig,
    db,
    mail::{Email, SentMessage, Transport},
    testing::prelude::*,
};

#[derive(Clone)]
struct CapturingTransport {
    captured: Arc<Mutex<Vec<String>>>,
    entered: Arc<tokio::sync::Notify>,
    release: Arc<tokio::sync::Notify>,
}

impl Transport for CapturingTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let address = email
            .to()
            .first()
            .ok_or_else(|| laravel::Error::msg("missing synthetic recipient"))?;
        self.captured.lock().unwrap().push(address.to_string());
        if address.to_string() == "allowed@example.test" {
            self.entered.notify_one();
            self.release.notified().await;
        }
        Ok(SentMessage::new("synthetic-receipt"))
    }
}

async fn connect(url: &str) -> laravel::Result<tokio_postgres::Client> {
    let (client, connection) = tokio_postgres::connect(url, tokio_postgres::NoTls)
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    tokio::spawn(async move {
        let _ = connection.await;
    });
    Ok(client)
}

#[laravel::test]
async fn a_revoked_confirmation_must_not_reach_transport_when_the_queue_worker_runs(
    app: Application,
) -> laravel::Result<()> {
    // Use real committed transactions rather than the refresh_database savepoints. Clone no data;
    // create a fresh database on the explicit source server and remove it even on a test panic.
    let leased = db::query!("SELECT current_database()")
        .scalar::<String>()
        .await?
        .unwrap();
    let settings = app.config().section::<app::config::services::TestDatabaseUrls>();
    let source = settings
        .database_url
        .as_ref()
        .ok_or_else(|| laravel::Error::msg("explicit test database URL is required"))?;
    let mut url = url::Url::parse(source).map_err(|error| laravel::Error::msg(error.to_string()))?;
    url.set_path(&format!("/{leased}"));
    let admin = connect(url.as_str()).await?;
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|error| laravel::Error::msg(error.to_string()))?;
    let name = format!(
        "newsletter_confirmation_{}",
        bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
    );
    admin
        .batch_execute(&format!("CREATE DATABASE {name}"))
        .await
        .map_err(|e| laravel::Error::msg(e.to_string()))?;
    url.set_path(&format!("/{name}"));
    let url = url.to_string();
    let outcome = tokio::spawn(async move {
        let captured = Arc::new(Mutex::new(Vec::new()));
        let entered = Arc::new(tokio::sync::Notify::new());
        let release = Arc::new(tokio::sync::Notify::new());
        let transport = CapturingTransport { captured: captured.clone(), entered: entered.clone(), release: release.clone() };
        let committed = app::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            // Deliberately discard all ambient credentials and use only a local capturing transport.
            .replace_env(laravel::config::Env::default())
            .with_envs([
                ("APP_ENV", "testing"),
                ("APP_DEBUG", "true"),
                ("BCRYPT_ROUNDS", "4"),
                ("APP_KEY", "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="),
                ("DB_CONNECTION", "postgres"),
                ("DATABASE_URL", url.as_str()),
                ("DB_WRITE_URL", url.as_str()),
                ("DB_READ_HOSTS", url.as_str()),
                ("LARAVEL_CLOUD", "false"),
                ("MAIL_MAILER", "fixture_capture"),
                ("MAIL_FROM_ADDRESS", "sender@example.test"),
                ("QUEUE_CONNECTION", "database"),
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
            .with_config(|config, _| {
                config
                    .mail
                    .add_mailer("fixture_capture", MailerConfig::custom("fixture_capture"));
            })
            .with_services(move |app| {
                app.mail().extend("fixture_capture", move |_, _| {
                    let transport = transport.clone();
                    async move { Ok(transport) }
                });
            })
            .create();
        committed.command("migrate --force").await.assert_successful();
        committed
            .scope(async || {
                let owner = User::factory().create().await?;
                committed
                    .post(urls::create_workspace()?)
                    .acting_as(&owner)
                    .json(json!({"name":"Confirmation gate"}))
                    .await
                    .assert_ok();
                let workspace = db::table("workspaces")
                    .filter(db::col("name").eq("Confirmation gate"))
                    .value::<uuid::Uuid>("id")
                    .await?
                    .unwrap();
                committed
                    .get(format!("/w/{workspace}/newsletters"))
                    .acting_as(&owner)
                    .await
                    .assert_inertia()
                    .component("Newsletters");
                for email in ["revoked@example.test", "allowed@example.test"] {
                    committed
                        .post(urls::newsletter_subscribe(workspace)?)
                        .form([("email", email), ("consent", "true")])
                        .await
                        .assert_redirect();
                }
                // Both subscribe requests have committed and no real transport has executed yet.
                assert_eq!(db::table("jobs").count().await?, 2);
                assert!(captured.lock().unwrap().is_empty());
                let subscriber = db::table("newsletter_subscribers")
                    .filter(db::col("email").eq("revoked@example.test"))
                    .value::<uuid::Uuid>("id")
                    .await?
                    .unwrap();
                committed
                    .post(urls::newsletter_subscriber_unsubscribe(workspace, subscriber)?)
                    .acting_as(&owner)
                    .await
                    .assert_redirect();
                committed
                    .assert_database_has(
                        "newsletter_subscribers",
                        json!({"id":subscriber,"status":"unsubscribed"}),
                    )
                    .await;
                let allowed_reference: String = db::query!("SELECT m.provider_ref FROM newsletter_confirmation_messages m JOIN newsletter_subscribers s ON s.id=m.subscriber_id WHERE s.email='allowed@example.test'")
                    .scalar().await?.unwrap();
                // Duplicate wakeup carries only the outbox reference, not a pre-rendered email.
                app::newsletters::infrastructure::DispatchConfirmation { reference: allowed_reference.clone() }.dispatch().await?;
                let jobs = db::query!("SELECT payload FROM jobs").select().await?;
                assert_eq!(jobs.len(), 3);
                for job in jobs {
                    let payload: serde_json::Value = serde_json::from_str(&job.try_get::<String>("payload")?)
                        .map_err(laravel::Error::from)?;
                    assert_ne!(payload["job"], "laravel.mail.deliver.v1");
                    assert_eq!(payload["data"].as_object().unwrap().len(), 1);
                    assert!(payload["data"]["reference"].is_string());
                }
                // The queue and scheduler share one authoritative claim. While the provider
                // is blocked, the scheduler cannot resend and the independent DB connection
                // can acquire both consent locks (no transaction across external I/O).
                tokio::time::timeout(std::time::Duration::from_secs(15), async {
                    let (worker, probe) = tokio::join!(
                        committed.command("queue:work --max-jobs=3 --max-time=8 --sleep=1"),
                        async {
                            entered.notified().await;
                            let mut independent = connect(&url).await?;
                            let tx = independent.transaction().await.map_err(|e| laravel::Error::msg(e.to_string()))?;
                            let address_locked: bool = tx.query_one("SELECT pg_try_advisory_xact_lock(hashtextextended('newsletter-address:' || 'allowed@example.test',0))", &[]).await.map_err(|e| laravel::Error::msg(e.to_string()))?.get(0);
                            assert!(address_locked);
                            assert_eq!(tx.query("SELECT 1 FROM newsletter_subscribers s JOIN workspaces w ON w.id=s.workspace_id WHERE s.email='allowed@example.test' FOR UPDATE OF s,w SKIP LOCKED", &[]).await.map_err(|e| laravel::Error::msg(e.to_string()))?.len(), 1);
                            tx.rollback().await.map_err(|e| laravel::Error::msg(e.to_string()))?;
                            app::newsletters::infrastructure::dispatch().await?;
                            assert_eq!(*captured.lock().unwrap(), ["allowed@example.test"]);
                            release.notify_one();
                            Ok::<_,laravel::Error>(())
                        }
                    );
                    probe?;
                    worker.assert_successful();
                    Ok::<_,laravel::Error>(())
                }).await.map_err(|_| laravel::Error::msg("worker/probe did not finish"))??;
                assert_eq!(db::table("jobs").count().await?, 0);
                assert_eq!(
                    *captured.lock().unwrap(),
                    ["allowed@example.test"],
                    "only the still-authorized confirmation may reach the transport"
                );
                committed.assert_database_has("newsletter_confirmation_messages", json!({"provider_ref":allowed_reference,"send_state":"accepted","attempts":1})).await;
                committed.assert_database_has("newsletter_confirmation_messages", json!({"subscriber_id":subscriber,"send_state":"cancelled","attempts":0})).await;
                // Simulate broker failure without contacting a real queue or provider.
                db::transaction(async |tx| { tx.query("ALTER TABLE jobs RENAME TO jobs_unavailable").statement().await?; Ok(()) }).await?;
                committed.post(urls::newsletter_subscribe(workspace)?)
                    .form([("email", "fallback@example.test"), ("consent","true")])
                    .await.assert_redirect();
                db::transaction(async |tx| { tx.query("ALTER TABLE jobs_unavailable RENAME TO jobs").statement().await?; Ok(()) }).await?;
                assert_eq!(db::table("jobs").count().await?, 0);
                assert_eq!(*captured.lock().unwrap(), ["allowed@example.test"]);
                committed.assert_database_has("newsletter_confirmation_messages", json!({"send_state":"pending","attempts":0})).await;
                // Force the campaign claim's correlation write to fail, not the confirmation
                // path or the monitor. The independent fallback must still process the outbox.
                let campaign = db::transaction(async move |tx| {
                    let subscriber: uuid::Uuid = tx.query("INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status) SELECT $1,id,'campaign-error@example.test','fixture',1,'subscribed' FROM newsletter_publications WHERE workspace_id=$1 LIMIT 1 RETURNING id").bind(workspace).select_one().await?.unwrap().try_get("id")?;
                    let campaign: uuid::Uuid = tx.query("INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,revision,state,created_at,updated_at) SELECT $1,id,'Fixture','Fixture',1,'queued',1,1 FROM newsletter_publications WHERE workspace_id=$1 LIMIT 1 RETURNING id").bind(workspace).select_one().await?.unwrap().try_get("id")?;
                    tx.query("INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,publication_id) SELECT $1,$2,publication_id FROM newsletter_campaigns WHERE id=$1").bind(campaign).bind(subscriber).statement().await?;
                    tx.query("ALTER TABLE newsletter_delivery_correlations RENAME TO campaign_correlations_unavailable").statement().await?;
                    Ok(campaign)
                }).await?;
                assert!(app::newsletters::infrastructure::dispatch_monitored().await.is_err());
                // Campaign claims commit before their final transport authorization. A
                // failed correlation write must leave this attempt fenced, without I/O.
                let unsent_claim = json!({"campaign_id":campaign,"state":"sending","attempts":1,"provider_message_id":null,"provider_outcome":null});
                committed.assert_database_has("newsletter_deliveries", unsent_claim.clone()).await;
                assert_eq!(*captured.lock().unwrap(), ["allowed@example.test", "fallback@example.test"]);
                let failed = db::table("newsletter_dispatch_monitor").value::<i64>("last_failed_at").await?;
                assert!(failed.is_some());
                db::transaction(async move |tx| {
                    tx.query("ALTER TABLE campaign_correlations_unavailable RENAME TO newsletter_delivery_correlations").statement().await?;
                    let correlated = tx.query("SELECT count(*) FROM newsletter_delivery_correlations c JOIN newsletter_deliveries d ON d.provider_ref=c.provider_ref WHERE d.campaign_id=$1").bind(campaign).scalar::<i64>().await?;
                    assert_eq!(correlated, Some(0), "the failed gate committed no provider correlation");
                    Ok(())
                }).await?;
                // A fresh dispatcher must not immediately resend the live, fenced claim,
                // even once the correlation table is available again.
                app::newsletters::infrastructure::dispatch().await?;
                committed.assert_database_has("newsletter_deliveries", unsent_claim).await;
                assert_eq!(*captured.lock().unwrap(), ["allowed@example.test", "fallback@example.test"]);
                db::transaction(async move |tx| {
                    tx.query("DELETE FROM newsletter_campaigns WHERE id=$1").bind(campaign).statement().await?;
                    Ok(())
                }).await?;
                // An outstanding consent lock defers rather than spends an attempt or marks
                // the message uncertain. Release it and assert real recovery.
                committed.post(urls::newsletter_subscribe(workspace)?)
                    .form([("email", "contended@example.test"), ("consent","true")])
                    .await.assert_redirect();
                let mut independent = connect(&url).await?;
                let tx = independent.transaction().await.map_err(|e| laravel::Error::msg(e.to_string()))?;
                tx.query_one("SELECT pg_advisory_xact_lock(hashtextextended('newsletter-address:' || 'contended@example.test',0))", &[]).await.map_err(|e| laravel::Error::msg(e.to_string()))?;
                tokio::time::timeout(std::time::Duration::from_secs(3), app::newsletters::infrastructure::dispatch()).await
                    .map_err(|_| laravel::Error::msg("dispatcher waited on consent lock"))??;
                assert_eq!(*captured.lock().unwrap(), ["allowed@example.test", "fallback@example.test"]);
                let contended_reference: String = db::query!("SELECT m.provider_ref FROM newsletter_confirmation_messages m JOIN newsletter_subscribers s ON s.id=m.subscriber_id WHERE s.email='contended@example.test'").scalar().await?.unwrap();
                committed.assert_database_has("newsletter_confirmation_messages", json!({"provider_ref":contended_reference,"send_state":"pending","attempts":0})).await;
                tx.rollback().await.map_err(|e| laravel::Error::msg(e.to_string()))?;
                db::transaction(async |tx| { tx.query("UPDATE newsletter_confirmation_messages SET retry_at=0 WHERE provider_ref=$1").bind(&contended_reference).statement().await?; Ok(()) }).await?;
                committed.command("queue:work --max-jobs=1 --max-time=5 --sleep=1").await.assert_successful();
                assert_eq!(*captured.lock().unwrap(), ["allowed@example.test", "fallback@example.test","contended@example.test"]);
                // An earlier wakeup cannot send after a fresh consent cycle changes the digest.
                let old_reference: String = db::query!("SELECT provider_ref FROM newsletter_confirmation_messages WHERE subscriber_id={subscriber}").scalar().await?.unwrap();
                committed.post(urls::newsletter_subscribe(workspace)?)
                    .form([("email", "revoked@example.test"), ("consent","true")])
                    .await.assert_redirect();
                // Simulate an old pending outbox that was never consumed, alongside the fresh one.
                db::transaction(async |tx| { tx.query("UPDATE newsletter_confirmation_messages SET send_state='pending' WHERE provider_ref=$1").bind(&old_reference).statement().await?; Ok(()) }).await?;
                app::newsletters::infrastructure::DispatchConfirmation { reference: old_reference.clone() }.dispatch().await?;
                committed.command("queue:work --max-jobs=2 --max-time=5 --sleep=1").await.assert_successful();
                committed.assert_database_has("newsletter_confirmation_messages", json!({"provider_ref":old_reference,"send_state":"cancelled","attempts":0})).await;
                committed.assert_database_has("newsletter_confirmation_messages", json!({"subscriber_id":subscriber,"send_state":"accepted","attempts":1})).await;
                committed.assert_database_has("newsletter_subscribers", json!({"id":subscriber,"consent_generation":1,"status":"pending"})).await;
                assert_eq!(*captured.lock().unwrap(), ["allowed@example.test", "fallback@example.test","contended@example.test","revoked@example.test"]);
                Ok(())
            })
            .await
    })
    .await;
    admin
        .batch_execute(&format!("DROP DATABASE {name} WITH (FORCE)"))
        .await
        .map_err(|e| laravel::Error::msg(e.to_string()))?;
    outcome.map_err(|e| laravel::Error::msg(e.to_string()))?
}

#[path = "../database/migrations/2026_12_30_020000_newsletter_confirmation_accepted.rs"]
mod accepted_migration;

#[laravel::test]
async fn upgrade_preserves_legacy_acknowledgement_and_adds_provider_acceptance(
    _app: Application,
) -> laravel::Result<()> {
    db::transaction(async |tx| {
        tx.query("ALTER TABLE newsletter_confirmation_messages DROP CONSTRAINT newsletter_confirmation_messages_send_state_check, ADD CONSTRAINT newsletter_confirmation_messages_send_state_check CHECK(send_state IN ('pending','sending','queued','uncertain','cancelled','failed'))").statement().await?;
        tx.query("INSERT INTO newsletter_confirmation_messages(provider_ref,recipient_encrypted,confirmation_digest,token_encrypted,send_state) VALUES('legacy','synthetic','legacy-digest','synthetic','queued')").statement().await?;
        accepted_migration::migrate(tx).await?;
        let row=tx.query("SELECT send_state FROM newsletter_confirmation_messages WHERE provider_ref='legacy'").select_one().await?.unwrap();
        assert_eq!(row.try_get::<String>("send_state")?, "queued");
        tx.query("UPDATE newsletter_confirmation_messages SET send_state='accepted' WHERE provider_ref='legacy'").statement().await?;
        tx.query("DO $$ BEGIN UPDATE newsletter_confirmation_messages SET send_state='invalid' WHERE provider_ref='legacy'; RAISE EXCEPTION 'invalid state permitted'; EXCEPTION WHEN check_violation THEN NULL; END $$").statement().await?;
        Ok(())
    }).await
}
