use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use std::time::{Duration, Instant};

use app::newsletters::delivery::{MAX_CONCURRENCY_PER_WORKSPACE, deliver_one_with, dispatch_with};
use app::newsletters::ports::{DeliveryMode, MailError, MailReceipt, Mailer, OutboundMessage};
use laravel::{
    db::{self, col},
    http::client,
    testing::prelude::*,
};

struct SyntheticDelayMailer {
    prefix: &'static str,
    delay: Duration,
    sent: AtomicUsize,
    in_flight: AtomicUsize,
    max_in_flight: AtomicUsize,
}

impl SyntheticDelayMailer {
    fn new(prefix: &'static str, delay: Duration) -> Self {
        Self {
            prefix,
            delay,
            sent: AtomicUsize::new(0),
            in_flight: AtomicUsize::new(0),
            max_in_flight: AtomicUsize::new(0),
        }
    }
}

impl Mailer for SyntheticDelayMailer {
    async fn deliver(&self, _message: OutboundMessage, mode: DeliveryMode) -> Result<MailReceipt, MailError> {
        assert_eq!(mode, DeliveryMode::Immediate);
        let current = self.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
        self.max_in_flight.fetch_max(current, Ordering::SeqCst);
        tokio::time::sleep(self.delay).await;
        self.in_flight.fetch_sub(1, Ordering::SeqCst);
        let seq = self.sent.fetch_add(1, Ordering::SeqCst) + 1;
        Ok(MailReceipt {
            provider_message_id: Some(format!("{}-{seq}", self.prefix)),
        })
    }
}

async fn seed_queued_campaign(name: &str, subscriber_count: i64) -> laravel::Result<(uuid::Uuid, uuid::Uuid)> {
    let name = name.to_owned();
    db::transaction(async move |tx| {
        let workspace: uuid::Uuid = tx
            .query("INSERT INTO workspaces(name,created_at,updated_at) VALUES($1,NOW(),NOW()) RETURNING id")
            .bind(name)
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        let now = laravel::now().timestamp().as_second();
        let publication: uuid::Uuid = tx
            .query("INSERT INTO newsletter_publications(workspace_id,name,created_at,updated_at) VALUES($1,'Main',$2,$2) RETURNING id")
            .bind(workspace)
            .bind(now)
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        let campaign: uuid::Uuid = tx
            .query(
                "INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,revision,state,created_at,updated_at)
                 VALUES($1,$2,'Batch benchmark','Hello subscriber',1,'queued',$3,$3) RETURNING id",
            )
            .bind(workspace)
            .bind(publication)
            .bind(now)
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        tx.query(
            "INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status)
             SELECT $1,$2,'bench-'||n||'@example.test','import',$3,'subscribed'
             FROM generate_series(1,$4::BIGINT) n",
        )
        .bind(workspace)
        .bind(publication)
        .bind(now)
        .bind(subscriber_count)
        .statement()
        .await?;
        tx.query(
            "INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,publication_id)
             SELECT $1,s.id,$2 FROM newsletter_subscribers s WHERE s.publication_id=$2",
        )
        .bind(campaign)
        .bind(publication)
        .statement()
        .await?;
        Ok((workspace, campaign))
    })
    .await
}

#[laravel::test]
async fn dispatch_with_executes_multiple_mailer_calls_in_flight_concurrently(_app: Application) -> laravel::Result<()> {
    let (_workspace, campaign) = seed_queued_campaign("Concurrency regression", 16).await?;
    let mailer = SyntheticDelayMailer::new("concurrency", Duration::from_millis(80));

    dispatch_with(&mailer).await?;

    let sent = mailer.sent.load(Ordering::SeqCst);
    let max_in_flight = mailer.max_in_flight.load(Ordering::SeqCst);
    assert_eq!(sent, 16);
    assert!(
        max_in_flight >= 2,
        "expected >= 2 concurrent Mailer::deliver calls in flight, observed {max_in_flight}"
    );
    assert!(
        max_in_flight <= MAX_CONCURRENCY_PER_WORKSPACE,
        "expected <= {MAX_CONCURRENCY_PER_WORKSPACE} concurrent Mailer::deliver calls per workspace, observed {max_in_flight}"
    );
    let remaining = db::table("newsletter_deliveries")
        .filter(col("campaign_id").eq(campaign))
        .filter(col("state").eq("sent"))
        .count()
        .await?;
    assert_eq!(remaining, 16);
    Ok(())
}

#[laravel::test]
async fn benchmark_500_deliveries_achieves_speedup_and_sql_reduction(_app: Application) -> laravel::Result<()> {
    const TOTAL: i64 = 500;
    const SERIAL_SAMPLE: usize = 50;
    let transport_delay = Duration::from_millis(50);

    let sql_counter = Arc::new(AtomicUsize::new(0));
    let listener_counter = Arc::clone(&sql_counter);
    db::listen(move |_| {
        listener_counter.fetch_add(1, Ordering::Relaxed);
    });

    // Measure serial deliver_one_with baseline on a 50-recipient sample and scale to 500
    // (deliver_one_with is strictly O(N) per recipient).
    let (_serial_ws, serial_campaign) = seed_queued_campaign("Serial baseline", SERIAL_SAMPLE as i64).await?;
    let serial_mailer = SyntheticDelayMailer::new("serial", transport_delay);
    sql_counter.store(0, Ordering::SeqCst);
    let serial_start = Instant::now();
    for _ in 0..SERIAL_SAMPLE {
        assert!(deliver_one_with(&serial_mailer).await?);
    }
    let serial_sample_elapsed = serial_start.elapsed();
    let serial_sample_sql = sql_counter.load(Ordering::SeqCst);
    assert_eq!(
        db::table("newsletter_deliveries")
            .filter(col("campaign_id").eq(serial_campaign))
            .filter(col("state").eq("sent"))
            .count()
            .await?,
        SERIAL_SAMPLE as u64
    );

    // Measure batched + bounded-concurrent dispatch_with on the full 500-subscriber dataset.
    let (_batch_ws, batch_campaign) = seed_queued_campaign("Batched 500 benchmark", TOTAL).await?;
    let batch_mailer = SyntheticDelayMailer::new("batch", transport_delay);
    sql_counter.store(0, Ordering::SeqCst);
    let batch_start = Instant::now();
    dispatch_with(&batch_mailer).await?;
    let batch_elapsed = batch_start.elapsed();
    let batch_sql = sql_counter.load(Ordering::SeqCst);

    assert_eq!(batch_mailer.sent.load(Ordering::SeqCst), TOTAL as usize);
    assert_eq!(
        db::table("newsletter_deliveries")
            .filter(col("campaign_id").eq(batch_campaign))
            .filter(col("state").eq("sent"))
            .count()
            .await?,
        TOTAL as u64
    );

    let projected_serial_500_secs = serial_sample_elapsed.as_secs_f64() * (TOTAL as f64 / SERIAL_SAMPLE as f64);
    let batch_secs = batch_elapsed.as_secs_f64();
    let speedup = projected_serial_500_secs / batch_secs;

    let serial_sql_per_recipient = serial_sample_sql as f64 / SERIAL_SAMPLE as f64;
    let batch_sql_per_recipient = batch_sql as f64 / TOTAL as f64;
    let sql_reduction_pct = (1.0 - (batch_sql_per_recipient / serial_sql_per_recipient)) * 100.0;

    eprintln!(
        "Benchmark (500 deliveries, 50ms transport): serial={projected_serial_500_secs:.2}s ({serial_sql_per_recipient:.2} SQL/recipient), batched={batch_secs:.2}s ({batch_sql_per_recipient:.2} SQL/recipient), speedup={speedup:.2}x, sql_reduction={sql_reduction_pct:.1}%, max_in_flight={}",
        batch_mailer.max_in_flight.load(Ordering::SeqCst)
    );

    assert!(
        speedup >= 5.0,
        "expected >= 5.0x wall-clock speedup on 500 deliveries, got {speedup:.2}x (serial={projected_serial_500_secs:.2}s, batch={batch_secs:.2}s)"
    );
    assert!(
        sql_reduction_pct >= 70.0,
        "expected >= 70% SQL statement reduction per recipient, got {sql_reduction_pct:.1}% (serial={serial_sql_per_recipient:.2}, batch={batch_sql_per_recipient:.2})"
    );
    Ok(())
}

fn secure_app() -> Application {
    app::testing::configure()
        .with_env("APP_URL", "https://hub.example.test")
        .create()
}

#[laravel::test(app = secure_app)]
async fn provider_accounts_queried_at_most_once_per_workspace_per_tick(_app: Application) -> laravel::Result<()> {
    let mut responses = client::sequence();
    for seq in 1..=10 {
        responses = responses.push(json!({"id": format!("email_cached_{seq}")}));
    }
    let http = client::fake()
        .with("api.resend.com/emails", responses)
        .prevent_stray_requests();

    let (workspace, campaign) = seed_queued_campaign("Cached provider tick", 5).await?;
    let initial_key = "re_tick_one_secret_key";
    let encrypted_key = laravel::crypt::encrypt_string(initial_key)?;
    let now = laravel::now().timestamp().as_second();

    db::transaction(async move |tx| {
        let publication: uuid::Uuid = tx
            .query("SELECT id FROM newsletter_publications WHERE workspace_id=$1 LIMIT 1")
            .bind(workspace)
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        tx.query(
            "INSERT INTO newsletter_provider_accounts(workspace_id,provider,encrypted_key,key_last_four,created_at,updated_at)
             VALUES($1,'resend',$2,'_key',$3,$3)",
        )
        .bind(workspace)
        .bind(encrypted_key)
        .bind(now)
        .statement()
        .await?;
        let domain: uuid::Uuid = tx
            .query(
                "INSERT INTO newsletter_domains(workspace_id,provider,provider_domain_id,domain_name,region,status,records,created_at,updated_at)
                 VALUES($1,'resend','dom_1','news.example.test','us-east-1','verified','[]',$2,$2) RETURNING id",
            )
            .bind(workspace)
            .bind(now)
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        tx.query(
            "INSERT INTO newsletter_publication_senders(workspace_id,publication_id,domain_id,from_name,from_email,updated_at)
             VALUES($1,$2,$3,'News','hello@news.example.test',$4)",
        )
        .bind(workspace)
        .bind(publication)
        .bind(domain)
        .bind(now)
        .statement()
        .await?;

        // Also seed 3 pending confirmation messages for the same workspace to verify
        // both campaign and confirmation lanes share the same tick-scoped cache.
        for index in 0..3 {
            let email = format!("confirm-{index}@example.test");
            let token = format!("{index:064x}");
            let digest = {
                use sha2::{Digest, Sha256};
                Sha256::digest(token.as_bytes())
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect::<String>()
            };
            let subscriber: uuid::Uuid = tx
                .query(
                    "INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status,confirmation_digest,confirmation_expires)
                     VALUES($1,$2,$3,'public form',$4,'pending',$5,$6) RETURNING id",
                )
                .bind(workspace)
                .bind(publication)
                .bind(&email)
                .bind(now)
                .bind(&digest)
                .bind(now + 86_400)
                .select_one()
                .await?
                .unwrap()
                .try_get("id")?;
            let recipient_encrypted = laravel::crypt::encrypt(email)?;
            let token_encrypted = laravel::crypt::encrypt(token)?;
            tx.query(
                "INSERT INTO newsletter_confirmation_messages(provider_ref,subscriber_id,recipient_encrypted,confirmation_digest,token_encrypted,send_state)
                 VALUES($1,$2,$3,$4,$5,'pending')",
            )
            .bind(format!("confirm-ref-{index}"))
            .bind(subscriber)
            .bind(recipient_encrypted)
            .bind(digest)
            .bind(token_encrypted)
            .statement()
            .await?;
        }
        Ok(())
    })
    .await?;

    let provider_queries = Arc::new(AtomicUsize::new(0));
    let listener_counter = Arc::clone(&provider_queries);
    db::listen(move |info| {
        if info.sql.contains("newsletter_provider_accounts") {
            listener_counter.fetch_add(1, Ordering::SeqCst);
        }
    });

    app::newsletters::infrastructure::dispatch().await?;

    assert_eq!(
        provider_queries.load(Ordering::SeqCst),
        1,
        "expected newsletter_provider_accounts to be queried once per workspace per tick"
    );
    assert_eq!(
        db::table("newsletter_deliveries")
            .filter(col("campaign_id").eq(campaign))
            .filter(col("state").eq("sent"))
            .count()
            .await?,
        5
    );
    assert_eq!(
        db::table("newsletter_confirmation_messages")
            .filter(col("send_state").eq("accepted"))
            .count()
            .await?,
        3
    );
    http.assert_sent_count(8);

    // Rotate the workspace API key and enqueue one more delivery; the next tick must see the new key.
    let rotated_key = "re_tick_two_rotated_key";
    let rotated_encrypted = laravel::crypt::encrypt_string(rotated_key)?;
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_provider_accounts SET encrypted_key=$1 WHERE workspace_id=$2 AND provider='resend'")
            .bind(rotated_encrypted)
            .bind(workspace)
            .statement()
            .await?;
        let publication: uuid::Uuid = tx
            .query("SELECT id FROM newsletter_publications WHERE workspace_id=$1 LIMIT 1")
            .bind(workspace)
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        let subscriber: uuid::Uuid = tx
            .query(
                "INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status)
                 VALUES($1,$2,'rotated@example.test','import',$3,'subscribed') RETURNING id",
            )
            .bind(workspace)
            .bind(publication)
            .bind(now)
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        tx.query("INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,publication_id) VALUES($1,$2,$3)")
            .bind(campaign)
            .bind(subscriber)
            .bind(publication)
            .statement()
            .await?;
        Ok(())
    })
    .await?;

    provider_queries.store(0, Ordering::SeqCst);
    app::newsletters::infrastructure::dispatch().await?;

    assert_eq!(provider_queries.load(Ordering::SeqCst), 1);
    http.assert_sent_count(9);
    http.assert_sent(|request| {
        request.url() == "https://api.resend.com/emails"
            && request.has_header("authorization", "Bearer re_tick_two_rotated_key")
            && request.data()["to"] == json!(["rotated@example.test"])
    });
    Ok(())
}
