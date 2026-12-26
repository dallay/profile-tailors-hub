use app::{
    http::handlers::newsletters,
    models::User,
    newsletters::ports::{DeliveryMode, MailError, MailReceipt, Mailer, OutboundMessage},
    routes::web::urls,
};
use laravel::{
    db::{self, col},
    prelude::route,
    testing::prelude::*,
    time::ToSpan,
};
use sha2::{Digest, Sha256};

mod newsletter_support;

fn invalid_encryption_key_app() -> Application {
    app::testing::configure().with_env("APP_KEY", "invalid-key").create()
}

fn resend_delivery_app() -> Application {
    app::testing::configure()
        .with_envs([
            ("MAIL_MAILER", "resend"),
            ("RESEND_API_KEY", "re_test"),
            ("MAIL_FROM_ADDRESS", "newsletters@example.test"),
        ])
        .create()
}

async fn direct_postgres_connection(url: &str) -> laravel::Result<tokio_postgres::Client> {
    let (client, connection) = tokio_postgres::connect(url, tokio_postgres::NoTls)
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    tokio::spawn(async move {
        let _ = connection.await;
    });
    Ok(client)
}

/// The test database on the connection's source server, for sessions opened outside the harness.
/// The harness numbers its copies on the source, never on a separate write endpoint such as
/// `DB_WRITE_URL`.
fn session_url(urls: &app::config::services::TestDatabaseUrls, database: &str) -> laravel::Result<url::Url> {
    let base = urls
        .database_url
        .as_ref()
        .ok_or_else(|| laravel::Error::msg("test database URL is missing"))?;
    let mut url = url::Url::parse(base).map_err(|error| laravel::Error::msg(error.to_string()))?;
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

async fn main_publication(tx: &mut laravel::db::Transaction<'_>, workspace: uuid::Uuid) -> laravel::Result<uuid::Uuid> {
    let now = laravel::now().timestamp().as_second();
    tx.query(
        "INSERT INTO newsletter_publications(workspace_id,name,created_at,updated_at)
         VALUES($1,'Main publication',$2,$2) ON CONFLICT DO NOTHING",
    )
    .bind(workspace)
    .bind(now)
    .statement()
    .await?;
    tx.query("SELECT id FROM newsletter_publications WHERE workspace_id=$1 ORDER BY id LIMIT 1")
        .bind(workspace)
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(500))?
        .try_get("id")
}

#[laravel::test]
async fn public_newsletter_page_shares_an_empty_account_name_for_guests(app: Application) -> laravel::Result<()> {
    app.get(urls::newsletter_subscribe_form(uuid::Uuid::from_u128(1))?)
        .await
        .assert_inertia()
        .component("NewsletterPublic")
        .equals("accountName", "");
    Ok(())
}

#[laravel::test]
async fn authenticated_public_newsletter_page_shares_the_account_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get(urls::newsletter_subscribe_form(uuid::Uuid::from_u128(1))?)
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("NewsletterPublic")
        .equals("accountName", &user.name);
    Ok(())
}

#[laravel::test]
async fn public_subscription_uses_an_inertia_redirect(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post(urls::create_workspace()?)
        .acting_as(&owner)
        .json(json!({"name":"Newsletter redirect"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Newsletter redirect"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    app.get(format!("/w/{workspace}/newsletters"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Newsletters");
    let mail = laravel::mail::fake();

    app.post(urls::newsletter_subscribe(workspace)?)
        .form([("email", "visitor@example.test"), ("consent", "true")])
        .await
        .assert_redirect();

    mail.assert_queued_to::<laravel::mail::Message>("visitor@example.test");
    app.assert_database_has(
        "newsletter_subscribers",
        json!({"email":"visitor@example.test","status":"pending"}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn newsletter_management_forms_use_inertia_redirects(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post(urls::create_workspace()?)
        .acting_as(&owner)
        .json(json!({"name":"Newsletter forms"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Newsletter forms"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let subscribers = urls::newsletter_subscribers(workspace)?;

    app.post(&subscribers)
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([
            ("email", "person@example.test"),
            ("consent_source", "Signup form"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    app.post(urls::newsletter_campaigns(workspace)?)
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([("subject", "Hello"), ("body", "Draft body")])
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn newsletter_mutations_redirect_to_the_current_list_state(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post(app::routes::web::urls::create_workspace()?)
        .acting_as(&owner)
        .json(json!({"name":"Newsletter pagination redirect"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Newsletter pagination redirect"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let list_state = "?subscribers_page=1&campaigns_page=3&tab=subscribers";
    let action = format!("{}{list_state}", route!(newsletters::create, workspace)?);

    app.post(action)
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([("subject", "Page state"), ("body", "Draft")])
        .await
        .assert_redirect_to(format!("/w/{workspace}/newsletters{list_state}"));

    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let expected = format!("/w/{workspace}/newsletters{list_state}");
    app.post(format!(
        "{}{list_state}",
        urls::newsletter_campaign_update(workspace, campaign)?
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([("subject", "Updated"), ("body", "Draft 2"), ("revision", "1")])
    .await
    .assert_redirect_to(&expected);
    app.post(format!("{}{list_state}", urls::newsletter_subscribers(workspace)?))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([
            ("email", "page-state@example.test"),
            ("consent_source", "Form"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect_to(&expected);
    // Sent once a reader exists: an empty audience is a review blocker.
    let review = newsletter_support::review_token(&app, &owner, workspace, campaign)
        .await
        .expect("an owner gets a review token");
    app.post(format!(
        "{}{list_state}",
        urls::newsletter_campaign_send(workspace, campaign)?
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([("revision", "2"), ("review", review.as_str()), ("acknowledged", "true")])
    .await
    .assert_redirect_to(&expected);

    let subscriber = db::table("newsletter_subscribers")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    app.post(format!(
        "{}{list_state}",
        urls::newsletter_subscriber_unsubscribe(workspace, subscriber)?
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([("confirm", "true")])
    .await
    .assert_redirect_to(expected);

    Ok(())
}

#[laravel::test]
async fn subscribers_and_drafts_are_private_and_suppressions_persist(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    app.post(urls::create_workspace()?)
        .acting_as(&owner)
        .json(json!({"name":"Newsletter test"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Newsletter test"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let root = urls::newsletter_index(workspace)?;
    app.get(&root).await.assert_redirect();
    app.get(&root).acting_as(&other).await.assert_not_found();
    app.get(format!("/w/{workspace}/feedback"))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.get(format!("/w/{workspace}/feedback"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Feedback");
    let subscriber = urls::newsletter_subscribers(workspace)?;
    let valid = json!({"email":" Person@Example.test ","consent_source":"Web form 2026-12-01","confirmed":true});
    app.post(&subscriber)
        .acting_as(&other)
        .json(valid.clone())
        .await
        .assert_not_found();
    app.post(&subscriber)
        .acting_as(&owner)
        .json(json!({"email":"person@example.test","consent_source":"form","confirmed":false}))
        .await
        .assert_status(422);
    app.post(&subscriber)
        .acting_as(&owner)
        .form([
            ("email", " Person@Example.test "),
            ("consent_source", "Web form 2026-12-01"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    let id = db::table("newsletter_subscribers")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let unsubscribe = urls::newsletter_subscriber_unsubscribe(workspace, id)?;
    app.post(&unsubscribe)
        .acting_as(&other)
        .json(json!({}))
        .await
        .assert_not_found();
    app.post(&unsubscribe)
        .acting_as(&owner)
        .form([("confirm", "true")])
        .await
        .assert_redirect();
    app.post(&subscriber)
        .acting_as(&owner)
        .form([
            ("email", " Person@Example.test "),
            ("consent_source", "Web form 2026-12-01"),
            ("confirmed", "true"),
        ])
        .await
        .assert_status(409);
    app.assert_database_has(
        "newsletter_subscribers",
        json!({"id":id,"email":"person@example.test","status":"unsubscribed"}),
    )
    .await;
    let drafts = urls::newsletter_campaigns(workspace)?;
    app.post(&drafts)
        .acting_as(&owner)
        .form([("subject", "Hello"), ("body", "First draft")])
        .await
        .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    app.post(urls::newsletter_campaign_update(workspace, campaign)?)
        .acting_as(&other)
        .json(json!({"subject":"Wrong","body":"No","revision":1}))
        .await
        .assert_not_found();
    app.post(urls::newsletter_campaign_update(workspace, campaign)?)
        .acting_as(&owner)
        .form([("subject", "Updated"), ("body", "Next draft"), ("revision", "1")])
        .await
        .assert_redirect();
    app.post(urls::newsletter_campaign_update(workspace, campaign)?)
        .acting_as(&owner)
        .json(json!({"subject":"Stale","body":"No","revision":1}))
        .await
        .assert_status(409);
    app.assert_database_has("newsletter_campaigns", json!({"id":campaign,"subject":"Updated"}))
        .await;
    let actions = db::transaction(async move |tx| {
        let row = tx
            .query("SELECT COUNT(*) AS total, COUNT(*) FILTER (WHERE payload->>'action'='subscriber_added') AS subscriber_added, COUNT(*) FILTER (WHERE payload->>'action'='subscriber_unsubscribed') AS subscriber_unsubscribed, COUNT(*) FILTER (WHERE payload->>'action'='newsletter_draft_saved') AS newsletter_draft_saved FROM outbox_events WHERE kind=$1 AND stream_id=$2")
            .bind("workspaces.changed.v1")
            .bind(format!("workspace:{workspace}"))
            .select_one()
            .await?
            .unwrap();
        Ok((
            row.try_get::<i64>("total")?,
            row.try_get::<i64>("subscriber_added")?,
            row.try_get::<i64>("subscriber_unsubscribed")?,
            row.try_get::<i64>("newsletter_draft_saved")?,
        ))
    })
    .await?;
    assert_eq!(actions, (5, 1, 1, 2));
    Ok(())
}

#[laravel::test]
async fn public_confirmation_and_unsubscribe_are_explicit_and_scoped(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post(urls::create_workspace()?)
        .acting_as(&owner)
        .json(json!({"name":"Public list"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Public list"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    app.get(format!("/w/{workspace}/newsletters"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Newsletters");
    let mail = laravel::mail::fake();
    let signup = urls::newsletter_subscribe(workspace)?;
    app.post(&signup)
        .json(json!({"email":"visitor@example.test","consent":false}))
        .await
        .assert_status(422);
    app.post(&signup)
        .form([("email", "visitor@example.test"), ("consent", "true")])
        .await
        .assert_redirect();
    mail.assert_queued_to::<laravel::mail::Message>("visitor@example.test");
    let subscriber = db::table("newsletter_subscribers").filter(col("workspace_id").eq(workspace));
    let id = subscriber.clone().value::<uuid::Uuid>("id").await?.unwrap();
    app.assert_database_has("newsletter_subscribers", json!({"id":id,"status":"pending"}))
        .await;
    let captured = std::sync::Mutex::new(String::new());
    mail.assert_queued_where::<laravel::mail::Message>(|queued| {
        let token = queued
            .text()
            .and_then(|text| text.split("/newsletters/confirm/").nth(1))
            .and_then(|part| part.split_whitespace().next());
        if let Some(token) = token {
            *captured.lock().unwrap() = token.to_owned();
            true
        } else {
            false
        }
    });
    let token = captured.into_inner().unwrap();
    app.get(urls::newsletter_confirm_form(&token)?).await.assert_ok();
    app.assert_database_has("newsletter_subscribers", json!({"id":id,"status":"pending"}))
        .await;
    app.post(urls::newsletter_confirm(&token)?).await.assert_redirect();
    app.post(urls::newsletter_confirm(&token)?).await.assert_not_found();
    let token = app::newsletters::unsubscribe::link_token(workspace, id, 0)?;
    app.get(urls::newsletter_unsubscribe_form(&token)?).await.assert_ok();
    app.post(urls::newsletter_unsubscribe(&token)?).await.assert_redirect();
    app.assert_database_has("newsletter_subscribers", json!({"id":id,"status":"unsubscribed"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn confirmation_expiry_is_checked_after_waiting_for_the_address_lock(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let email = "delayed-confirmation@example.test";
    let token = "c".repeat(64);
    let token_hash = Sha256::digest(token.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let now = laravel::now().timestamp().as_second();
    let workspace: uuid::Uuid = db::transaction(async move |tx| {
        let workspace: uuid::Uuid = tx
            .query("INSERT INTO workspaces(name,created_at,updated_at) VALUES($1,NOW(),NOW()) RETURNING id")
            .bind("Delayed confirmation")
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        let publication = main_publication(tx, workspace).await?;
        tx.query("INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status,confirmation_digest,confirmation_expires) VALUES($1,$2,$3,'public form',$4,'pending',$5,$6)")
            .bind(workspace)
            .bind(publication)
            .bind(email)
            .bind(now)
            .bind(token_hash)
            .bind(now + 60)
            .statement()
            .await?;
        Ok(workspace)
    })
    .await?;

    let current_database = db::query!("SELECT current_database()")
        .scalar::<String>()
        .await?
        .unwrap();
    let test_url = session_url(
        app.config().section::<app::config::services::TestDatabaseUrls>(),
        &current_database,
    )?;
    let locker = direct_postgres_connection(test_url.as_str()).await?;
    let observer = direct_postgres_connection(test_url.as_str()).await?;
    let lock_database = observer
        .query_one("SELECT current_database()", &[])
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?
        .get::<_, String>(0);
    assert_eq!(lock_database, current_database);

    locker
        .batch_execute("BEGIN")
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    locker
        .query_one(
            "SELECT pg_advisory_xact_lock(hashtextextended('newsletter-address:' || $1,0))",
            &[&email],
        )
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;

    let path = app::routes::web::urls::newsletter_confirm(&token)?;
    let confirmation = std::future::IntoFuture::into_future(app.post(path));
    tokio::pin!(confirmation);
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        tokio::select! {
            _ = &mut confirmation => return Err(laravel::Error::msg("confirmation completed while the address lock was held")),
            _ = tokio::time::sleep(std::time::Duration::from_millis(10)) => {}
        }
        let waiting = observer
            .query_one(
                "SELECT COUNT(*) FROM pg_locks WHERE locktype='advisory' AND NOT granted AND database=(SELECT oid FROM pg_database WHERE datname=current_database())",
                &[],
            )
            .await
            .map_err(|error| laravel::Error::msg(error.to_string()))?
            .get::<_, i64>(0);
        if waiting > 0 {
            break;
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(laravel::Error::msg("confirmation did not wait for the address lock"));
        }
    }

    app.travel(2.days());
    locker
        .batch_execute("COMMIT")
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    confirmation.await.assert_not_found();
    app.assert_database_has(
        "newsletter_subscribers",
        json!({"workspace_id":workspace,"email":email,"status":"pending"}),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn public_signup_after_suppression_release_clears_the_local_delivery_block(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post(urls::create_workspace()?)
        .acting_as(&owner)
        .json(json!({"name":"Released suppression"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Released suppression"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    app.get(format!("/w/{workspace}/newsletters"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Newsletters");
    let email = "released@example.test";
    let signup = urls::newsletter_subscribe(workspace)?;
    let mail = laravel::mail::fake();
    app.post(&signup)
        .form([("email", email), ("consent", "true")])
        .await
        .assert_redirect();
    let subscriber = db::table("newsletter_subscribers")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    db::transaction(async move |tx| {
        let now = laravel::now().timestamp().as_second();
        tx.query("INSERT INTO newsletter_global_suppressions(email,reason,created_at) VALUES($1,'bounced',$2)")
            .bind(email)
            .bind(now)
            .statement()
            .await?;
        tx.query("INSERT INTO newsletter_provider_suppressions(workspace_id,subscriber_id,reason,created_at) VALUES($1,$2,'bounced',$3)")
            .bind(workspace)
            .bind(subscriber)
            .bind(now)
            .statement()
            .await?;
        tx.query("UPDATE newsletter_subscribers SET status='unsubscribed',unsubscribed_at=$1,confirmation_digest=NULL,confirmation_expires=NULL WHERE id=$2")
            .bind(now)
            .bind(subscriber)
            .statement()
            .await?;
        tx.query("DELETE FROM newsletter_global_suppressions WHERE email=$1")
            .bind(email)
            .statement()
            .await?;
        Ok(())
    })
    .await?;

    app.post(&signup)
        .form([("email", email), ("consent", "true")])
        .await
        .assert_redirect();
    let first_token = std::sync::Mutex::new(String::new());
    mail.assert_queued_where::<laravel::mail::Message>(|queued| {
        let token = queued
            .text()
            .and_then(|text| text.split("/newsletters/confirm/").nth(1))
            .and_then(|part| part.split_whitespace().next());
        if let Some(token) = token {
            if first_token.lock().unwrap().is_empty() {
                *first_token.lock().unwrap() = token.to_owned();
            }
            true
        } else {
            false
        }
    });
    let token = std::sync::Mutex::new(String::new());
    mail.assert_queued_where::<laravel::mail::Message>(|queued| {
        let candidate = queued
            .text()
            .and_then(|text| text.split("/newsletters/confirm/").nth(1))
            .and_then(|part| part.split_whitespace().next());
        if let Some(candidate) = candidate
            && candidate != *first_token.lock().unwrap()
        {
            *token.lock().unwrap() = candidate.to_owned();
            return true;
        }
        false
    });
    let token = token.into_inner().unwrap();
    app.post(urls::newsletter_confirm(&token)?).await.assert_redirect();
    app.assert_database_has("newsletter_subscribers", json!({"id":subscriber,"status":"subscribed"}))
        .await;
    app.assert_database_count("newsletter_provider_suppressions", 0).await;
    Ok(())
}

#[laravel::test]
async fn repeated_confirmation_request_preserves_the_previous_digest(app: Application) -> laravel::Result<()> {
    let email = "retry-confirmation@example.test";
    let existing_token = "a".repeat(64);
    let old_digest = Sha256::digest(existing_token.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let existing_digest = old_digest.clone();
    let now = laravel::now().timestamp().as_second();
    let workspace: uuid::Uuid = db::transaction(async move |tx| {
        let workspace: uuid::Uuid = tx
            .query("INSERT INTO workspaces(name,created_at,updated_at) VALUES($1,NOW(),NOW()) RETURNING id")
            .bind("Queue failure")
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        let publication = main_publication(tx, workspace).await?;
        tx.query("INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status,confirmation_digest,confirmation_expires) VALUES($1,$2,$3,'public form',$4,'pending',$5,$6)")
            .bind(workspace)
            .bind(publication)
            .bind(email)
            .bind(now)
            .bind(existing_digest)
            .bind(now + 86_400)
            .statement()
            .await?;
        Ok(workspace)
    })
    .await?;

    app.post(urls::newsletter_subscribe(workspace)?)
        .form([("email", email), ("consent", "true")])
        .await
        .assert_redirect();

    let digest = db::table("newsletter_subscribers")
        .filter(col("workspace_id").eq(workspace))
        .value::<String>("confirmation_digest")
        .await?
        .unwrap();
    assert_eq!(digest, old_digest);
    app.post(urls::newsletter_confirm(&existing_token)?)
        .await
        .assert_redirect();
    app.assert_database_has("newsletter_subscribers", json!({"email":email,"status":"subscribed"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn newsletter_lists_can_reach_records_beyond_the_first_200(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post(urls::create_workspace()?)
        .acting_as(&owner)
        .json(json!({"name":"Newsletter pagination"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Newsletter pagination"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let publication = db::transaction(async move |tx| main_publication(tx, workspace).await).await?;
    let now = laravel::now().timestamp().as_second();
    db::transaction(async move |tx| {
        tx.query("INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status) SELECT $1,$2,'subscriber-' || item || '@example.test','test',$3,'subscribed' FROM generate_series(1,205) AS item")
            .bind(workspace)
            .bind(publication)
            .bind(now)
            .statement()
            .await?;
        tx.query("INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,revision,state,created_at,updated_at) SELECT $1,$2,'Campaign ' || item,'Body',1,'draft',$3,$3 FROM generate_series(1,205) AS item")
            .bind(workspace)
            .bind(publication)
            .bind(now)
            .statement()
            .await?;
        Ok(())
    })
    .await?;

    let url = format!(
        "{}?publicationId={publication}&subscribers_page=3&campaigns_page=4&tab=drafts",
        urls::newsletter_index(workspace)?
    );
    let root = format!("/w/{workspace}/newsletters?publicationId={publication}");
    app.get(url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Newsletters")
        .has_count("subscribers.data", 50)
        .equals("subscribers.data.0.email", "subscriber-105@example.test")
        .equals("subscribers.current_page", 3)
        .equals(
            "subscribers.previous_page_url",
            format!("{root}&subscribers_page=2&campaigns_page=4&tab=subscribers"),
        )
        .equals(
            "subscribers.next_page_url",
            format!("{root}&subscribers_page=4&campaigns_page=4&tab=subscribers"),
        )
        .has_count("campaigns.data", 50)
        .equals("campaigns.data.0.subject", "Campaign 55")
        .equals("campaigns.current_page", 4)
        .equals(
            "campaigns.previous_page_url",
            format!("{root}&subscribers_page=3&campaigns_page=3&tab=drafts"),
        )
        .equals(
            "campaigns.next_page_url",
            format!("{root}&subscribers_page=3&campaigns_page=5&tab=drafts"),
        );
    Ok(())
}

#[laravel::test]
async fn exhausted_newsletter_outbox_events_can_be_recovered_by_the_workspace_consumer(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post(urls::create_workspace()?)
        .acting_as(&owner)
        .json(json!({"name":"Outbox recovery"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Outbox recovery"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    db::transaction(async move |tx| {
        tx.query("INSERT INTO outbox_events(kind,stream_id,payload,occurred_at,available_at,attempts,failed_at) VALUES($1,$2,$3::jsonb,NOW(),NOW()+INTERVAL '1 hour',10,NOW())")
            .bind("newsletters.changed.v1")
            .bind(format!("workspace:{workspace}"))
            .bind(json!({"workspace_id":workspace,"action":"subscriber_added"}).to_string())
            .statement()
            .await?;
        Ok(())
    })
    .await?;

    let recovered = app::newsletters::recover_outbox_events().await?;
    assert_eq!(recovered, 1);
    app.assert_database_has(
        "outbox_events",
        json!({"kind":"workspaces.changed.v1","stream_id":format!("workspace:{workspace}"),"attempts":0,"failed_at":null}),
    )
    .await;
    let connection = laravel::db::default_connection()?;
    for _ in 0..10 {
        if !app::outbox::dispatch_one(&connection, app::listeners::workspace_activity::apply).await? {
            break;
        }
    }
    app.assert_database_has(
        "workspace_activity",
        json!({"workspace_id":workspace,"action":"subscriber_added"}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn global_provider_suppression_rejects_an_existing_confirmation_token(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post(urls::create_workspace()?)
        .acting_as(&owner)
        .json(json!({"name":"Suppressed confirmation"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Suppressed confirmation"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    app.get(format!("/w/{workspace}/newsletters"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Newsletters");
    let mail = laravel::mail::fake();
    app.post(urls::newsletter_subscribe(workspace)?)
        .form([("email", "visitor@example.test"), ("consent", "true")])
        .await
        .assert_redirect();
    let subscriber = db::table("newsletter_subscribers")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let captured = std::sync::Mutex::new(String::new());
    mail.assert_queued_where::<laravel::mail::Message>(|queued| {
        let token = queued
            .text()
            .and_then(|text| text.split("/newsletters/confirm/").nth(1))
            .and_then(|part| part.split_whitespace().next());
        if let Some(token) = token {
            *captured.lock().unwrap() = token.to_owned();
            true
        } else {
            false
        }
    });
    let token = captured.into_inner().unwrap();
    db::transaction(async move |tx| {
        tx.query("INSERT INTO newsletter_global_suppressions(email,reason,created_at) VALUES($1,'bounced',$2)")
            .bind("visitor@example.test")
            .bind(laravel::now().timestamp().as_second())
            .statement()
            .await?;
        Ok(())
    })
    .await?;

    app.post(urls::newsletter_confirm(&token)?).await.assert_not_found();
    app.assert_database_has("newsletter_subscribers", json!({"id":subscriber,"status":"pending"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn campaigns_send_once_and_skip_unsubscribed_recipients(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post(urls::create_workspace()?)
        .acting_as(&owner)
        .json(json!({"name":"Campaign"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Campaign"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let root = urls::newsletter_index(workspace)?;
    for email in ["first@example.test", "second@example.test"] {
        app.post(format!("{root}/subscribers"))
            .acting_as(&owner)
            .form([
                ("email", email),
                ("consent_source", "confirmed signup"),
                ("confirmed", "true"),
            ])
            .await
            .assert_redirect();
    }
    let second = db::table("newsletter_subscribers")
        .filter(col("email").eq("second@example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    app.post(format!("{root}/campaigns"))
        .acting_as(&owner)
        .form([("subject", "Hello"), ("body", "Body")])
        .await
        .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let send = format!("{root}/campaigns/{campaign}/send");
    let review = newsletter_support::review_token(&app, &owner, workspace, campaign)
        .await
        .expect("an owner gets a review token");
    app.post(&send)
        .acting_as(&owner)
        .form([("revision", "1"), ("review", review.as_str()), ("acknowledged", "true")])
        .await
        .assert_redirect();
    app.post(&send)
        .acting_as(&owner)
        .form([("revision", "1"), ("review", review.as_str()), ("acknowledged", "true")])
        .await
        .assert_status(409);
    app.post(format!("{root}/subscribers/{second}/unsubscribe"))
        .acting_as(&owner)
        .form([("confirm", "true")])
        .await
        .assert_redirect();
    let mail = laravel::mail::fake();
    app::newsletters::infrastructure::dispatch().await?;
    app::newsletters::infrastructure::dispatch().await?;
    mail.assert_sent_to::<laravel::mail::Message>("first@example.test");
    mail.assert_sent_times::<laravel::mail::Message>(1);
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"subscriber_id":second,"state":"suppressed"}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn an_unsubscribe_after_a_delivery_claim_does_not_cancel_the_in_flight_message(
    app: Application,
) -> laravel::Result<()> {
    let now = laravel::now().timestamp().as_second();
    let (campaign, subscriber) = db::transaction(async move |tx| {
        let workspace: uuid::Uuid = tx
            .query("INSERT INTO workspaces(name,created_at,updated_at) VALUES($1,NOW(),NOW()) RETURNING id")
            .bind("In-flight unsubscribe")
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        let publication = main_publication(tx, workspace).await?;
        let subscriber: uuid::Uuid = tx
            .query("INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status) VALUES($1,$2,$3,'confirmed signup',$4,'subscribed') RETURNING id")
            .bind(workspace)
            .bind(publication)
            .bind("in-flight@example.test")
            .bind(now)
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        let campaign: uuid::Uuid = tx
            .query("INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,revision,state,created_at,updated_at) VALUES($1,$2,'Hello','Body',1,'queued',$3,$3) RETURNING id")
            .bind(workspace)
            .bind(publication)
            .bind(now)
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        tx.query("INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,publication_id) SELECT $1,$2,publication_id FROM newsletter_campaigns WHERE id=$1")
            .bind(campaign)
            .bind(subscriber)
            .statement()
            .await?;
        Ok((campaign, subscriber))
    })
    .await?;
    let mailer = UnsubscribeDuringDeliveryMailer {
        subscriber_id: subscriber,
        deliveries: std::sync::Mutex::new(0),
    };

    assert!(app::newsletters::delivery::deliver_one_with(&mailer).await?);
    assert_eq!(*mailer.deliveries.lock().unwrap(), 1);
    app.assert_database_has(
        "newsletter_subscribers",
        json!({"id":subscriber,"status":"unsubscribed"}),
    )
    .await;
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"subscriber_id":subscriber,"state":"sent"}),
    )
    .await;

    Ok(())
}

#[laravel::test(app = resend_delivery_app)]
async fn definitive_rejections_fail_but_timeouts_remain_uncertain(app: Application) -> laravel::Result<()> {
    let now = laravel::now().timestamp().as_second();
    let (campaign, rejected_subscriber, rate_limited_subscriber, timeout_subscriber) = db::transaction(async move |tx| {
        let workspace: uuid::Uuid = tx
            .query("INSERT INTO workspaces(name,created_at,updated_at) VALUES($1,NOW(),NOW()) RETURNING id")
            .bind("Definitive refusal")
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        let publication = main_publication(tx, workspace).await?;
        let subscriber: uuid::Uuid = tx
            .query("INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status) VALUES($1,$2,$3,'confirmed signup',$4,'subscribed') RETURNING id")
            .bind(workspace)
            .bind(publication)
            .bind("refused@example.test")
            .bind(now)
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        let rate_limited_subscriber: uuid::Uuid = tx
            .query("INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status) VALUES($1,$2,$3,'confirmed signup',$4,'subscribed') RETURNING id")
            .bind(workspace)
            .bind(publication)
            .bind("rate-limited@example.test")
            .bind(now)
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        let timeout_subscriber: uuid::Uuid = tx
            .query("INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status) VALUES($1,$2,$3,'confirmed signup',$4,'subscribed') RETURNING id")
            .bind(workspace)
            .bind(publication)
            .bind("timeout@example.test")
            .bind(now)
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        let campaign: uuid::Uuid = tx
            .query("INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,revision,state,created_at,updated_at) VALUES($1,$2,'Hello','Body',1,'queued',$3,$3) RETURNING id")
            .bind(workspace)
            .bind(publication)
            .bind(now)
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        tx.query("INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,publication_id) SELECT $1,$2,publication_id FROM newsletter_campaigns WHERE id=$1")
            .bind(campaign)
            .bind(subscriber)
            .statement()
            .await?;
        tx.query("INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,publication_id) SELECT $1,$2,publication_id FROM newsletter_campaigns WHERE id=$1")
            .bind(campaign)
            .bind(rate_limited_subscriber)
            .statement()
            .await?;
        tx.query("INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,publication_id) SELECT $1,$2,publication_id FROM newsletter_campaigns WHERE id=$1")
            .bind(campaign)
            .bind(timeout_subscriber)
            .statement()
            .await?;
        Ok((campaign, subscriber, rate_limited_subscriber, timeout_subscriber))
    })
    .await?;
    let http = laravel::http::client::fake().with(
        "api.resend.com/emails",
        laravel::http::client::sequence()
            .push(
                laravel::http::client::response()
                    .status(422)
                    .json(json!({"message":"invalid message"})),
            )
            .push(429)
            .push(408),
    );

    assert!(app::newsletters::infrastructure::deliver_one().await?);
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"subscriber_id":rejected_subscriber,"state":"failed"}),
    )
    .await;
    assert!(app::newsletters::infrastructure::deliver_one().await?);
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"subscriber_id":rate_limited_subscriber,"state":"pending"}),
    )
    .await;
    assert!(app::newsletters::infrastructure::deliver_one().await?);
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"subscriber_id":timeout_subscriber,"state":"uncertain"}),
    )
    .await;
    assert!(!app::newsletters::infrastructure::deliver_one().await?);
    http.assert_sent_count(3);

    Ok(())
}

#[laravel::test(app = resend_delivery_app)]
async fn rate_limited_delivery_respects_retry_after_and_stops_after_five_attempts(
    app: Application,
) -> laravel::Result<()> {
    app.freeze_time();
    let now = laravel::now().timestamp().as_second();
    let (campaign, subscriber) = db::transaction(async move |tx| {
        let workspace: uuid::Uuid = tx
            .query("INSERT INTO workspaces(name,created_at,updated_at) VALUES($1,NOW(),NOW()) RETURNING id")
            .bind("Bounded rate limit")
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        let publication = main_publication(tx, workspace).await?;
        let subscriber: uuid::Uuid = tx
            .query("INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status) VALUES($1,$2,$3,'confirmed signup',$4,'subscribed') RETURNING id")
            .bind(workspace)
            .bind(publication)
            .bind("retry-after@example.test")
            .bind(now)
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        let campaign: uuid::Uuid = tx
            .query("INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,revision,state,created_at,updated_at) VALUES($1,$2,'Hello','Body',1,'queued',$3,$3) RETURNING id")
            .bind(workspace)
            .bind(publication)
            .bind(now)
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        tx.query("INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,publication_id) SELECT $1,$2,publication_id FROM newsletter_campaigns WHERE id=$1")
            .bind(campaign)
            .bind(subscriber)
            .statement()
            .await?;
        Ok((campaign, subscriber))
    })
    .await?;
    let http = laravel::http::client::fake().with(
        "api.resend.com/emails",
        laravel::http::client::sequence()
            .push(
                laravel::http::client::response()
                    .status(429)
                    .header("Retry-After", "120"),
            )
            .push(429)
            .push(429)
            .push(429)
            .push(429),
    );

    for (attempt, delay) in [(1, 120), (2, 60), (3, 120), (4, 240), (5, 0)] {
        assert!(app::newsletters::infrastructure::deliver_one().await?);
        let row = db::transaction(async move |tx| {
            Ok(tx
                .query("SELECT state,attempts,retry_at,pre_io_claim_ref FROM newsletter_deliveries WHERE campaign_id=$1 AND subscriber_id=$2")
                .bind(campaign)
                .bind(subscriber)
                .select_one()
                .await?
                .unwrap())
        })
        .await?;
        assert_eq!(
            row.try_get::<String>("state")?,
            if attempt < 5 { "pending" } else { "failed" }
        );
        assert_eq!(row.try_get::<i32>("attempts")?, attempt);
        assert_eq!(row.try_get::<Option<String>>("pre_io_claim_ref")?, None);
        if attempt < 5 {
            let retry_at: i64 = row.try_get("retry_at")?;
            let expected_at = laravel::now().timestamp().as_second() + delay;
            assert_eq!(retry_at, expected_at);
            assert!(!app::newsletters::infrastructure::deliver_one().await?);
            http.assert_sent_count(attempt as usize);
            app.travel((delay - 1).seconds());
            assert!(!app::newsletters::infrastructure::deliver_one().await?);
            app.travel(1.seconds());
        } else {
            assert_eq!(row.try_get::<Option<i64>>("retry_at")?, None);
        }
    }
    assert!(!app::newsletters::infrastructure::deliver_one().await?);
    http.assert_sent_count(5);
    Ok(())
}

#[laravel::test]
async fn interrupted_deliveries_are_not_resent(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post(urls::create_workspace()?)
        .acting_as(&owner)
        .json(json!({"name":"Recovery"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Recovery"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    app.post(urls::newsletter_subscribers(workspace)?)
        .acting_as(&owner)
        .form([
            ("email", "recovery@example.test"),
            ("consent_source", "form"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    app.post(urls::newsletter_campaigns(workspace)?)
        .acting_as(&owner)
        .form([("subject", "Hello"), ("body", "Body")])
        .await
        .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let review = newsletter_support::review_token(&app, &owner, workspace, campaign)
        .await
        .expect("an owner gets a review token");
    app.post(urls::newsletter_campaign_send(workspace, campaign)?)
        .acting_as(&owner)
        .form([("revision", "1"), ("review", review.as_str()), ("acknowledged", "true")])
        .await
        .assert_redirect();
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_deliveries SET state='sending',claimed_at=$1 WHERE campaign_id=$2")
            .bind(laravel::now().timestamp().as_second() - 301)
            .bind(campaign)
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    let mail = laravel::mail::fake();
    app::newsletters::infrastructure::dispatch().await?;
    mail.assert_nothing_sent();
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"uncertain"}),
    )
    .await;
    Ok(())
}

#[derive(Default)]
struct RecordingMailer {
    messages: std::sync::Mutex<Vec<(OutboundMessage, DeliveryMode)>>,
}

impl Mailer for RecordingMailer {
    async fn deliver(&self, message: OutboundMessage, mode: DeliveryMode) -> Result<MailReceipt, MailError> {
        self.messages.lock().unwrap().push((message, mode));
        Ok(MailReceipt {
            provider_message_id: Some("normalized-provider-id".to_owned()),
        })
    }
}

struct UnsubscribeDuringDeliveryMailer {
    subscriber_id: uuid::Uuid,
    deliveries: std::sync::Mutex<usize>,
}

impl Mailer for UnsubscribeDuringDeliveryMailer {
    async fn deliver(&self, _message: OutboundMessage, _mode: DeliveryMode) -> Result<MailReceipt, MailError> {
        let subscriber_id = self.subscriber_id;
        db::transaction(async move |tx| {
            tx.query("UPDATE newsletter_subscribers SET status='unsubscribed',unsubscribed_at=$2 WHERE id=$1")
                .bind(subscriber_id)
                .bind(laravel::now().timestamp().as_second())
                .statement()
                .await?;
            Ok(())
        })
        .await
        .map_err(|_| MailError::Ambiguous)?;
        *self.deliveries.lock().unwrap() += 1;

        Ok(MailReceipt {
            provider_message_id: Some("in-flight-provider-message".to_owned()),
        })
    }
}

struct ReceiptAfterStateChangeMailer {
    state: &'static str,
    replacement_reference: Option<&'static str>,
    provider_outcome: Option<&'static str>,
    provider_message_id: Option<&'static str>,
}

impl Mailer for ReceiptAfterStateChangeMailer {
    async fn deliver(&self, message: OutboundMessage, _mode: DeliveryMode) -> Result<MailReceipt, MailError> {
        let reference = message
            .tags
            .into_iter()
            .find(|(name, _)| name == "newsletter_delivery")
            .unwrap()
            .1;
        let update_reference = reference.clone();
        db::transaction(async move |tx| {
            tx.query("UPDATE newsletter_deliveries SET state=$1,provider_ref=COALESCE($2,provider_ref),provider_outcome=COALESCE($3,provider_outcome),provider_message_id=COALESCE($4,provider_message_id) WHERE provider_ref=$5")
                .bind(self.state)
                .bind(self.replacement_reference)
                .bind(self.provider_outcome)
                .bind(self.provider_message_id)
                .bind(update_reference)
                .statement()
                .await?;
            Ok(())
        })
        .await
        .expect("the expired claim is marked uncertain");
        Ok(MailReceipt {
            provider_message_id: Some(format!("receipt-{reference}")),
        })
    }
}

#[laravel::test(app = invalid_encryption_key_app)]
async fn delivery_preparation_failure_does_not_consume_the_claim(app: Application) -> laravel::Result<()> {
    let now = laravel::now().timestamp().as_second();
    let (campaign, subscriber) = db::transaction(async move |tx| {
        let workspace: uuid::Uuid = tx
            .query("INSERT INTO workspaces(name,created_at,updated_at) VALUES($1,NOW(),NOW()) RETURNING id")
            .bind("Preparation failure")
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        let publication = main_publication(tx, workspace).await?;
        let subscriber: uuid::Uuid = tx
            .query("INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status) VALUES($1,$2,$3,$4,$5,'subscribed') RETURNING id")
            .bind(workspace)
            .bind(publication)
            .bind("preparation@example.test")
            .bind("confirmed")
            .bind(now)
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        let campaign: uuid::Uuid = tx
            .query("INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,revision,state,created_at,updated_at) VALUES($1,$2,$3,$4,1,'queued',$5,$5) RETURNING id")
            .bind(workspace)
            .bind(publication)
            .bind("Hello")
            .bind("Body")
            .bind(now)
            .select_one()
            .await?
            .unwrap()
            .try_get("id")?;
        tx.query("INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,publication_id) SELECT $1,$2,publication_id FROM newsletter_campaigns WHERE id=$1")
            .bind(campaign)
            .bind(subscriber)
            .statement()
            .await?;
        Ok((campaign, subscriber))
    })
    .await?;
    let mailer = RecordingMailer::default();

    assert!(app::newsletters::delivery::deliver_one_with(&mailer).await.is_err());
    assert!(mailer.messages.lock().unwrap().is_empty());
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"subscriber_id":subscriber,"state":"pending"}),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn successful_receipt_resolves_its_expired_uncertain_claim(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post(urls::create_workspace()?)
        .acting_as(&owner)
        .json(json!({"name":"Expired receipt"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Expired receipt"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    app.post(urls::newsletter_subscribers(workspace)?)
        .acting_as(&owner)
        .form([
            ("email", "expired@example.test"),
            ("consent_source", "confirmed signup"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    app.post(urls::newsletter_subscribers(workspace)?)
        .acting_as(&owner)
        .form([
            ("email", "reclaimed@example.test"),
            ("consent_source", "confirmed signup"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    app.post(urls::newsletter_subscribers(workspace)?)
        .acting_as(&owner)
        .form([
            ("email", "webhook@example.test"),
            ("consent_source", "confirmed signup"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    app.post(urls::newsletter_campaigns(workspace)?)
        .acting_as(&owner)
        .form([("subject", "Hello"), ("body", "Body")])
        .await
        .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let review = newsletter_support::review_token(&app, &owner, workspace, campaign)
        .await
        .expect("an owner gets a review token");
    app.post(urls::newsletter_campaign_send(workspace, campaign)?)
        .acting_as(&owner)
        .form([("revision", "1"), ("review", review.as_str()), ("acknowledged", "true")])
        .await
        .assert_redirect();

    let expired_subscriber = db::table("newsletter_subscribers")
        .filter(col("email").eq("expired@example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let reclaimed_subscriber = db::table("newsletter_subscribers")
        .filter(col("email").eq("reclaimed@example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let webhook_subscriber = db::table("newsletter_subscribers")
        .filter(col("email").eq("webhook@example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    assert!(
        app::newsletters::delivery::deliver_one_with(&ReceiptAfterStateChangeMailer {
            state: "uncertain",
            replacement_reference: None,
            provider_outcome: None,
            provider_message_id: None,
        })
        .await?
    );

    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"subscriber_id":expired_subscriber,"state":"sent"}),
    )
    .await;
    let receipt = db::transaction(async move |tx| {
        let row = tx
            .query("SELECT provider_ref,provider_message_id FROM newsletter_deliveries WHERE campaign_id=$1 AND subscriber_id=$2")
            .bind(campaign)
            .bind(expired_subscriber)
            .select_one()
            .await?
            .unwrap();
        Ok((row.try_get::<String>("provider_ref")?, row.try_get::<String>("provider_message_id")?))
    })
    .await?;
    assert_eq!(receipt.1, format!("receipt-{}", receipt.0));
    assert!(
        app::newsletters::delivery::deliver_one_with(&ReceiptAfterStateChangeMailer {
            state: "sending",
            replacement_reference: Some("replacement-claim"),
            provider_outcome: None,
            provider_message_id: None,
        })
        .await?
    );
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"subscriber_id":reclaimed_subscriber,"state":"sending","provider_ref":"replacement-claim","provider_message_id":null}),
    )
    .await;
    assert!(
        app::newsletters::delivery::deliver_one_with(&ReceiptAfterStateChangeMailer {
            state: "sent",
            replacement_reference: None,
            provider_outcome: Some("delivered"),
            provider_message_id: Some("webhook-message-id"),
        })
        .await?
    );
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"subscriber_id":webhook_subscriber,"state":"sent","provider_outcome":"delivered","provider_message_id":"webhook-message-id"}),
    )
    .await;
    Ok(())
}

async fn queue_test_campaign(app: &Application) -> laravel::Result<uuid::Uuid> {
    let owner = User::factory().create().await?;
    app.post(urls::create_workspace()?)
        .acting_as(&owner)
        .json(json!({"name":"Injected mailer"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Injected mailer"))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    app.post(urls::newsletter_subscribers(workspace)?)
        .acting_as(&owner)
        .form([
            ("email", "injected@example.test"),
            ("consent_source", "form"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    app.post(urls::newsletter_campaigns(workspace)?)
        .acting_as(&owner)
        .form([("subject", "Port test"), ("body", "Message body")])
        .await
        .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let review = newsletter_support::review_token(app, &owner, workspace, campaign)
        .await
        .expect("an owner gets a review token");
    app.post(urls::newsletter_campaign_send(workspace, campaign)?)
        .acting_as(&owner)
        .form([("revision", "1"), ("review", review.as_str()), ("acknowledged", "true")])
        .await
        .assert_redirect();

    Ok(campaign)
}

#[laravel::test]
async fn campaign_delivery_uses_an_injected_mailer_and_persists_its_normalized_result(
    app: Application,
) -> laravel::Result<()> {
    let campaign = queue_test_campaign(&app).await?;
    let mailer = RecordingMailer::default();
    assert!(app::newsletters::delivery::deliver_one_with(&mailer).await?);
    let (message, mode) = mailer.messages.into_inner().unwrap().remove(0);

    assert_eq!(mode, DeliveryMode::Immediate);
    assert_eq!(message.recipient, "injected@example.test");
    assert_eq!(message.subject, "Port test");
    assert!(message.text.contains("Message body"));
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"sent","provider_message_id":"normalized-provider-id"}),
    )
    .await;
    Ok(())
}

struct SlowMailer;

impl Mailer for SlowMailer {
    async fn deliver(&self, message: OutboundMessage, _: DeliveryMode) -> Result<MailReceipt, MailError> {
        let reference = message.tags[0].1.clone();
        db::transaction(async move |tx| {
            tx.query("UPDATE newsletter_deliveries SET state='uncertain' WHERE provider_ref=$1 AND state='sending' RETURNING campaign_id")
                .bind(reference).select_one().await?.unwrap();
            Ok(())
        }).await.unwrap();
        Ok(MailReceipt {
            provider_message_id: Some("late-receipt".to_owned()),
        })
    }
}

#[laravel::test]
async fn late_success_reconciles_the_expired_claim(app: Application) -> laravel::Result<()> {
    let campaign = queue_test_campaign(&app).await?;
    assert!(app::newsletters::delivery::deliver_one_with(&SlowMailer).await?);
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":"sent","provider_message_id":"late-receipt"}),
    )
    .await;
    Ok(())
}

struct DispatchGate {
    started: tokio::sync::Notify,
    release: tokio::sync::Notify,
    sends: std::sync::atomic::AtomicUsize,
}

struct BlockingDispatchMailer(std::sync::Arc<DispatchGate>);

impl Mailer for BlockingDispatchMailer {
    async fn deliver(&self, _: OutboundMessage, _: DeliveryMode) -> Result<MailReceipt, MailError> {
        self.0.sends.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.0.started.notify_one();
        self.0.release.notified().await;
        Ok(MailReceipt {
            provider_message_id: Some("first-dispatch".to_owned()),
        })
    }
}

struct ImmediateDispatchMailer(std::sync::Arc<DispatchGate>);

impl Mailer for ImmediateDispatchMailer {
    async fn deliver(&self, _: OutboundMessage, _: DeliveryMode) -> Result<MailReceipt, MailError> {
        self.0.sends.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(MailReceipt {
            provider_message_id: Some("second-dispatch".to_owned()),
        })
    }
}

#[laravel::test]
async fn overlapping_dispatchers_send_a_claimed_delivery_once(app: Application) -> laravel::Result<()> {
    let campaign = queue_test_campaign(&app).await?;
    let gate = std::sync::Arc::new(DispatchGate {
        started: tokio::sync::Notify::new(),
        release: tokio::sync::Notify::new(),
        sends: std::sync::atomic::AtomicUsize::new(0),
    });
    let first_mailer = BlockingDispatchMailer(std::sync::Arc::clone(&gate));
    let second_mailer = ImmediateDispatchMailer(std::sync::Arc::clone(&gate));
    let first_dispatch = app::newsletters::delivery::dispatch_with(&first_mailer);
    tokio::pin!(first_dispatch);
    tokio::select! {
        result = &mut first_dispatch => {
            result?;
            return Err(laravel::Error::msg("first dispatch completed before delivery reached the mailer"));
        }
        result = tokio::time::timeout(std::time::Duration::from_secs(5), gate.started.notified()) => {
            result.map_err(|_| laravel::Error::msg("first delivery did not reach the mailer"))?;
        }
    }

    let second = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        app::newsletters::delivery::dispatch_with(&second_mailer),
    )
    .await;
    gate.release.notify_one();
    second.map_err(|_| laravel::Error::msg("second dispatcher did not finish"))??;
    tokio::time::timeout(std::time::Duration::from_secs(5), &mut first_dispatch)
        .await
        .map_err(|_| laravel::Error::msg("first dispatcher did not finish after release"))??;
    assert_eq!(gate.sends.load(std::sync::atomic::Ordering::SeqCst), 1);
    app.assert_database_has("newsletter_deliveries", json!({"campaign_id":campaign,"state":"sent"}))
        .await;
    Ok(())
}

// Each case holds the same per-address advisory lock as suppression and public signup. The
// claim must commit while that lock is held, but the provider must not be invoked yet.
#[derive(Clone, Copy)]
enum PreIoChange {
    OptOut,
    NewGeneration,
    Complaint,
    Bounce,
    LocalSuppression,
    ReplaceClaim,
    PauseAutomation,
    CancelAutomation,
    FailAutomation,
    InvalidSender,
    Archive,
    Contention,
    RowContention,
    PersistentRowContention,
    PriorAttemptSuppressed,
    MissingAutomation,
    PostGate,
    ExpiredBeforeGate,
    SweepBatch,
    SweepEvidence,
}

async fn final_delivery_barrier(app: &Application, change: PreIoChange) -> laravel::Result<()> {
    // Laravel's usual refresh_database wraps application transactions in savepoints. Exercise
    // actual commits using a new database on the source server already leased by the test harness.
    let leased = db::query!("SELECT current_database()")
        .scalar::<String>()
        .await?
        .unwrap();
    let mut url = session_url(
        app.config().section::<app::config::services::TestDatabaseUrls>(),
        &leased,
    )?;
    let admin = direct_postgres_connection(url.as_str()).await?;
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|error| laravel::Error::msg(error.to_string()))?;
    let name = format!(
        "newsletter_gate_{}",
        bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
    );
    // The identifier is a fixed prefix and random hex, never a caller-provided database name.
    admin
        .batch_execute(&format!("CREATE DATABASE {name}"))
        .await
        .map_err(|e| laravel::Error::msg(e.to_string()))?;
    url.set_path(&format!("/{name}"));
    let url = url.to_string();
    let run = tokio::spawn(async move {
        let committed = app::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            // No access to ambient provider credentials or real mail configuration.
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
                ("MAIL_MAILER", "log"),
                ("BROADCAST_CONNECTION", "discard"),
                ("CACHE_STORE", "memory"),
                ("FEATURE_STORE", "memory"),
                ("INERTIA_SSR", "false"),
                ("OTEL_SDK_DISABLED", "true"),
                ("PUBLISHING_DRIVER", "simulated"),
                ("QUEUE_CONNECTION", "sync"),
                ("REGISTRATION_OPEN", "false"),
                ("SEARCH_ENGINE", "database"),
                ("SESSION_DRIVER", "memory"),
                ("SMS_SENDER", "log"),
                ("THREADS_DRIVER", "simulated"),
                ("WORKFLOW_STORE", "memory"),
            ])
            .create();
        committed.command("migrate --force").await.assert_successful();
        committed
            .scope(async || exercise_final_delivery_barrier(&committed, change).await)
            .await
    })
    .await;
    // Drop the exact test-owned random database even if the scenario panics.
    admin
        .batch_execute(&format!("DROP DATABASE {name} WITH (FORCE)"))
        .await
        .map_err(|e| laravel::Error::msg(e.to_string()))?;
    run.map_err(|e| laravel::Error::msg(e.to_string()))?
}

async fn exercise_final_delivery_barrier(app: &Application, change: PreIoChange) -> laravel::Result<()> {
    let campaign = queue_test_campaign(app).await?;
    if matches!(change, PreIoChange::SweepBatch | PreIoChange::SweepEvidence) {
        return exercise_stale_sweep(app, campaign, change).await;
    }
    if matches!(change, PreIoChange::ExpiredBeforeGate) {
        app.freeze_time();
    }
    if matches!(change, PreIoChange::PostGate) {
        app.freeze_time();
        let initial_lease = laravel::now().timestamp().as_second();
        let database = db::query!("SELECT current_database()")
            .scalar::<String>()
            .await?
            .unwrap();
        let url = session_url(
            app.config().section::<app::config::services::TestDatabaseUrls>(),
            &database,
        )?;
        let locker = direct_postgres_connection(url.as_str()).await?;
        locker
            .batch_execute(
                "BEGIN; SELECT pg_advisory_xact_lock(hashtextextended('newsletter-address:injected@example.test',0))",
            )
            .await
            .map_err(|e| laravel::Error::msg(e.to_string()))?;
        let gate = std::sync::Arc::new(DispatchGate {
            started: tokio::sync::Notify::new(),
            release: tokio::sync::Notify::new(),
            sends: std::sync::atomic::AtomicUsize::new(0),
        });
        let mailer = BlockingDispatchMailer(std::sync::Arc::clone(&gate));
        let delivery = app::newsletters::delivery::deliver_one_with(&mailer);
        tokio::pin!(delivery);
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(3);
        loop {
            tokio::select! {
                _ = &mut delivery => return Err(laravel::Error::msg("delivery returned before lease refresh barrier")),
                _ = tokio::time::sleep(std::time::Duration::from_millis(10)) => {}
            }
            let row = locker
                .query_one(
                    "SELECT state,pre_io_claim_ref=provider_ref AS marked FROM newsletter_deliveries",
                    &[],
                )
                .await
                .map_err(|e| laravel::Error::msg(e.to_string()))?;
            if row.get::<_, String>(0) == "sending" {
                assert_eq!(row.get::<_, Option<bool>>(1), Some(true));
                break;
            }
            assert!(tokio::time::Instant::now() < deadline, "claim did not commit");
        }
        // The gate wins the row lock after the initial lease would have expired, then
        // atomically refreshes that lease. A subsequent sweep must observe the fresh lease.
        app.travel(301.seconds());
        let refreshed_lease = laravel::now().timestamp().as_second();
        assert!(refreshed_lease - initial_lease > 300);
        locker
            .batch_execute("COMMIT")
            .await
            .map_err(|e| laravel::Error::msg(e.to_string()))?;
        tokio::select! {
            _ = &mut delivery => return Err(laravel::Error::msg("delivery returned before entering transport")),
            signal = tokio::time::timeout(std::time::Duration::from_secs(5),gate.started.notified()) => signal.map_err(|_| laravel::Error::msg("transport did not start"))?,
        }
        app.assert_database_has(
            "newsletter_deliveries",
            json!({"campaign_id":campaign,"state":"sending","pre_io_claim_ref":null,"attempts":1}),
        )
        .await;
        assert_eq!(db::table("newsletter_delivery_correlations").count().await?, 1);
        assert_eq!(
            db::query!("SELECT claimed_at FROM newsletter_deliveries")
                .scalar::<i64>()
                .await?,
            Some(refreshed_lease)
        );
        app::newsletters::delivery::dispatch_with(&ImmediateDispatchMailer(std::sync::Arc::clone(&gate))).await?;
        app.assert_database_has(
            "newsletter_deliveries",
            json!({"campaign_id":campaign,"state":"sending","pre_io_claim_ref":null,"attempts":1}),
        )
        .await;
        assert_eq!(gate.sends.load(std::sync::atomic::Ordering::SeqCst), 1);
        // A post-gate provider attempt is uncertain on expiry, not a known no-send retry.
        app.travel(301.seconds());
        app::newsletters::delivery::dispatch_with(&ImmediateDispatchMailer(std::sync::Arc::clone(&gate))).await?;
        app.assert_database_has(
            "newsletter_deliveries",
            json!({"campaign_id":campaign,"state":"uncertain","attempts":1}),
        )
        .await;
        assert_eq!(gate.sends.load(std::sync::atomic::Ordering::SeqCst), 1);
        // Both the address and subscriber locks must be available while the fake provider is
        // awaiting its receipt. A revocation after final authorization cannot recall that send.
        tokio::time::timeout(
            std::time::Duration::from_secs(3),
            db::transaction(async move |tx| {
                tx.query(
                    "SELECT pg_advisory_xact_lock(hashtextextended('newsletter-address:injected@example.test',0))",
                )
                .select_one()
                .await?;
                tx.query("UPDATE newsletter_subscribers SET status='unsubscribed',unsubscribed_at=1")
                    .statement()
                    .await?;
                Ok(())
            }),
        )
        .await
        .map_err(|_| laravel::Error::msg("database lock leaked into provider I/O"))??;
        gate.release.notify_one();
        assert!(
            tokio::time::timeout(std::time::Duration::from_secs(3), &mut delivery)
                .await
                .map_err(|_| laravel::Error::msg("provider receipt failed to finish"))??
        );
        assert_eq!(gate.sends.load(std::sync::atomic::Ordering::SeqCst), 1);
        app.assert_database_has("newsletter_deliveries", json!({"campaign_id":campaign,"state":"sent"}))
            .await;
        app.assert_database_has(
            "newsletter_subscribers",
            json!({"email":"injected@example.test","status":"unsubscribed"}),
        )
        .await;
        return Ok(());
    }
    if matches!(
        change,
        PreIoChange::PauseAutomation
            | PreIoChange::CancelAutomation
            | PreIoChange::FailAutomation
            | PreIoChange::MissingAutomation
    ) {
        db::transaction(async move |tx| {
            for sql in [
                "INSERT INTO newsletter_sequences(workspace_id,publication_id,name,trigger,status,created_at,updated_at) SELECT workspace_id,publication_id,'Fixture sequence','subscriber_confirmed','active',1,1 FROM newsletter_campaigns",
                "INSERT INTO newsletter_sequence_steps(sequence_id,publication_id,position,kind,delay_days,created_at) SELECT id,publication_id,1,'wait',1,1 FROM newsletter_sequences",
                "INSERT INTO newsletter_sequence_runs(workspace_id,publication_id,sequence_id,subscriber_id,status,started_at) SELECT q.workspace_id,q.publication_id,q.id,s.id,'waiting',1 FROM newsletter_sequences q JOIN newsletter_subscribers s ON s.publication_id=q.publication_id",
                "INSERT INTO newsletter_sequence_step_runs(run_id,step_id,campaign_id,sequence_id,publication_id) SELECT r.id,st.id,c.id,r.sequence_id,r.publication_id FROM newsletter_sequence_runs r JOIN newsletter_sequence_steps st ON st.sequence_id=r.sequence_id JOIN newsletter_campaigns c ON c.publication_id=r.publication_id",
                "UPDATE newsletter_campaigns SET is_automation=true",
            ] {
                tx.query(sql).statement().await?;
            }
            Ok(())
        }).await?;
    }
    if matches!(change, PreIoChange::InvalidSender) {
        db::transaction(async move |tx| {
            tx.query("INSERT INTO newsletter_domains(workspace_id,provider,provider_domain_id,domain_name,region,status,created_at,updated_at) SELECT workspace_id,'resend','synthetic-domain','example.test','us-east-1','verified',1,1 FROM newsletter_campaigns").statement().await?;
            tx.query("UPDATE newsletter_campaigns SET sender_from_name='Fixture',sender_from_email='news@example.test',sender_domain_id=d.id FROM newsletter_domains d WHERE d.workspace_id=newsletter_campaigns.workspace_id").statement().await?;
            Ok(())
        }).await?;
    }
    let old_reference = if matches!(change, PreIoChange::PriorAttemptSuppressed) {
        struct RateLimited;
        impl Mailer for RateLimited {
            async fn deliver(&self, _: OutboundMessage, _: DeliveryMode) -> Result<MailReceipt, MailError> {
                Err(MailError::RateLimited {
                    retry_after_seconds: Some(31),
                })
            }
        }
        app.freeze_time();
        assert!(app::newsletters::delivery::deliver_one_with(&RateLimited).await?);
        app.travel(31.seconds());
        Some(
            db::table("newsletter_delivery_correlations")
                .value::<String>("provider_ref")
                .await?
                .unwrap(),
        )
    } else {
        None
    };
    let database = db::query!("SELECT current_database()")
        .scalar::<String>()
        .await?
        .unwrap();
    let url = session_url(
        app.config().section::<app::config::services::TestDatabaseUrls>(),
        &database,
    )?;
    let locker = direct_postgres_connection(url.as_str()).await?;
    let observer = direct_postgres_connection(url.as_str()).await?;
    assert_eq!(
        observer
            .query_one("SELECT current_database()", &[])
            .await
            .map_err(|e| laravel::Error::msg(e.to_string()))?
            .get::<_, String>(0),
        database
    );
    locker
        .batch_execute(
            "BEGIN; SELECT pg_advisory_xact_lock(hashtextextended('newsletter-address:injected@example.test',0))",
        )
        .await
        .map_err(|e| laravel::Error::msg(e.to_string()))?;
    let mailer = RecordingMailer::default();
    let dispatch = app::newsletters::delivery::deliver_one_with(&mailer);
    tokio::pin!(dispatch);
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        tokio::select! {
            result = &mut dispatch => {
                result?;
                return Err(laravel::Error::msg("provider dispatch finished before final authorization barrier was released"));
            },
            _ = tokio::time::sleep(std::time::Duration::from_millis(10)) => {}
        }
        let row = observer
            .query_one("SELECT state FROM newsletter_deliveries", &[])
            .await
            .map_err(|e| laravel::Error::msg(e.to_string()))?;
        if row.get::<_, String>(0) == "sending" {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "claim did not commit while address lock held"
        );
    }
    assert!(mailer.messages.lock().unwrap().is_empty());
    if matches!(change, PreIoChange::ExpiredBeforeGate) {
        // Claim is committed, gate is blocked on the independently held address lock.
        // Sweep wins the expired row; the original in-memory claim must never send.
        app.travel(301.seconds());
        app::newsletters::delivery::dispatch_with(&mailer).await?;
        app.assert_database_has("newsletter_deliveries", json!({"campaign_id":campaign,"state":"pending","attempts":0,"provider_ref":null,"pre_io_claim_ref":null,"claimed_at":null})).await;
        assert!(mailer.messages.lock().unwrap().is_empty());
        assert_eq!(db::table("newsletter_delivery_correlations").count().await?, 0);
        locker
            .batch_execute("COMMIT")
            .await
            .map_err(|e| laravel::Error::msg(e.to_string()))?;
        assert!(
            tokio::time::timeout(std::time::Duration::from_secs(5), &mut dispatch)
                .await
                .map_err(|_| laravel::Error::msg("expired claimant did not stop"))??
        );
        assert!(mailer.messages.lock().unwrap().is_empty());
        // Retry delay and fresh authorization are mandatory.
        assert!(!app::newsletters::delivery::deliver_one_with(&mailer).await?);
        db::transaction(async move |tx| {
            tx.query("UPDATE newsletter_subscribers SET status='unsubscribed',unsubscribed_at=1")
                .statement()
                .await?;
            Ok(())
        })
        .await?;
        app.travel(31.seconds());
        app::newsletters::delivery::dispatch_with(&mailer).await?;
        app.assert_database_has(
            "newsletter_deliveries",
            json!({"campaign_id":campaign,"state":"suppressed","pre_io_claim_ref":null}),
        )
        .await;
        assert!(mailer.messages.lock().unwrap().is_empty());
        return Ok(());
    }
    if matches!(
        change,
        PreIoChange::RowContention | PreIoChange::PersistentRowContention
    ) {
        // Transfer the barrier from the advisory lock to an exact delivery-row lock. A skipped
        // locked row must not be interpreted as a revoked subscriber or an absent claim.
        observer
            .batch_execute("BEGIN; SELECT 1 FROM newsletter_deliveries FOR UPDATE")
            .await
            .map_err(|e| laravel::Error::msg(e.to_string()))?;
        locker
            .batch_execute("COMMIT")
            .await
            .map_err(|e| laravel::Error::msg(e.to_string()))?;
        if matches!(change, PreIoChange::PersistentRowContention) {
            let error = tokio::time::timeout(std::time::Duration::from_secs(10), &mut dispatch)
                .await
                .map_err(|_| laravel::Error::msg("locked claim release was not bounded"))?
                .expect_err("cannot release independently locked claim");
            assert!(error.to_string().contains("contention"));
            assert!(mailer.messages.lock().unwrap().is_empty());
            observer
                .batch_execute("COMMIT")
                .await
                .map_err(|e| laravel::Error::msg(e.to_string()))?;
            app.assert_database_has(
                "newsletter_deliveries",
                json!({"campaign_id":campaign,"state":"sending","attempts":1}),
            )
            .await;
            assert_eq!(db::table("newsletter_delivery_correlations").count().await?, 0);
            app.travel(301.seconds());
            app::newsletters::delivery::dispatch_with(&mailer).await?;
            app.assert_database_has(
                "newsletter_deliveries",
                json!({"campaign_id":campaign,"state":"pending","attempts":0,"provider_ref":null,"pre_io_claim_ref":null,"claimed_at":null}),
            )
            .await;
            assert!(mailer.messages.lock().unwrap().is_empty());
            return Ok(());
        }
        tokio::select! {
            _ = &mut dispatch => return Err(laravel::Error::msg("contended row was treated as final")),
            _ = tokio::time::sleep(std::time::Duration::from_millis(250)) => {}
        }
        assert!(mailer.messages.lock().unwrap().is_empty());
        observer
            .batch_execute("COMMIT")
            .await
            .map_err(|e| laravel::Error::msg(e.to_string()))?;
        assert!(
            tokio::time::timeout(std::time::Duration::from_secs(5), &mut dispatch)
                .await
                .map_err(|_| laravel::Error::msg("row contention did not recover"))??
        );
        assert_eq!(mailer.messages.lock().unwrap().len(), 1);
        app.assert_database_has("newsletter_deliveries", json!({"campaign_id":campaign,"state":"sent"}))
            .await;
        return Ok(());
    }
    let (sql, expected) = match change {
        PreIoChange::OptOut | PreIoChange::PriorAttemptSuppressed => (
            "UPDATE newsletter_subscribers SET status='unsubscribed',unsubscribed_at=1",
            "suppressed",
        ),
        // Reconfirmed consent in a later generation does not authorize an old claim.
        PreIoChange::NewGeneration => (
            "UPDATE newsletter_subscribers SET consent_generation=consent_generation+1,status='subscribed'",
            "suppressed",
        ),
        // Independently exercise exclusion by each suppression table, even if a stale subscriber
        // status still says subscribed. The webhook tests cover the combined writes.
        PreIoChange::Complaint => (
            "INSERT INTO newsletter_global_suppressions(email,reason,created_at) SELECT email,'complained',1 FROM newsletter_subscribers",
            "suppressed",
        ),
        PreIoChange::Bounce => (
            "INSERT INTO newsletter_global_suppressions(email,reason,created_at) SELECT email,'bounced',1 FROM newsletter_subscribers",
            "suppressed",
        ),
        PreIoChange::LocalSuppression => (
            "INSERT INTO newsletter_provider_suppressions(workspace_id,subscriber_id,reason,created_at) SELECT workspace_id,id,'bounced',1 FROM newsletter_subscribers",
            "suppressed",
        ),
        PreIoChange::ReplaceClaim => (
            "UPDATE newsletter_deliveries SET provider_ref='replacement-claim',attempts=attempts+1",
            "sending",
        ),
        PreIoChange::PauseAutomation => ("UPDATE newsletter_sequences SET status='paused'", "pending"),
        PreIoChange::CancelAutomation => (
            "UPDATE newsletter_sequence_runs SET status='cancelled',finished_at=1",
            "suppressed",
        ),
        PreIoChange::FailAutomation => ("UPDATE newsletter_sequence_runs SET status='failed'", "failed"),
        PreIoChange::MissingAutomation => ("DELETE FROM newsletter_sequence_step_runs", "suppressed"),
        PreIoChange::InvalidSender => ("UPDATE newsletter_domains SET status='failed'", "failed"),
        PreIoChange::Archive => ("UPDATE workspaces SET archived_at=1", "suppressed"),
        PreIoChange::Contention => ("SELECT 1", "pending"),
        PreIoChange::RowContention
        | PreIoChange::PersistentRowContention
        | PreIoChange::PostGate
        | PreIoChange::ExpiredBeforeGate
        | PreIoChange::SweepBatch
        | PreIoChange::SweepEvidence => unreachable!(),
    };
    if matches!(change, PreIoChange::Contention) {
        assert!(
            tokio::time::timeout(std::time::Duration::from_secs(10), &mut dispatch)
                .await
                .map_err(|_| laravel::Error::msg("final gate did not bound contention"))??
        );
        locker
            .batch_execute("ROLLBACK")
            .await
            .map_err(|e| laravel::Error::msg(e.to_string()))?;
    } else {
        // Exercise the real RFC 8058 handler for the user revocation case. The other cases
        // manipulate the precise persisted decision to independently test each final predicate.
        if matches!(change, PreIoChange::OptOut | PreIoChange::PriorAttemptSuppressed) {
            let row = db::query!("SELECT id,workspace_id FROM newsletter_subscribers")
                .select_one()
                .await?
                .unwrap();
            let token = app::newsletters::unsubscribe::link_token(row.try_get("workspace_id")?, row.try_get("id")?, 0)?;
            app.post(urls::newsletter_unsubscribe(&token)?)
                .header("sec-fetch-site", "cross-site")
                .form([("List-Unsubscribe", "One-Click")])
                .await
                .assert_ok();
        } else {
            locker
                .batch_execute(sql)
                .await
                .map_err(|e| laravel::Error::msg(e.to_string()))?;
        }
        locker
            .batch_execute("COMMIT")
            .await
            .map_err(|e| laravel::Error::msg(e.to_string()))?;
        assert!(
            tokio::time::timeout(std::time::Duration::from_secs(5), &mut dispatch)
                .await
                .map_err(|_| laravel::Error::msg("final gate did not finish"))??
        );
    }
    assert!(mailer.messages.lock().unwrap().is_empty());
    app.assert_database_has(
        "newsletter_deliveries",
        json!({"campaign_id":campaign,"state":expected}),
    )
    .await;
    assert_eq!(
        db::table("newsletter_delivery_correlations").count().await?,
        u64::from(old_reference.is_some()),
        "only earlier provider attempts may have correlations"
    );
    if !matches!(change, PreIoChange::ReplaceClaim) {
        app.assert_database_has(
            "newsletter_deliveries",
            json!({"campaign_id":campaign,"pre_io_claim_ref":null}),
        )
        .await;
    }
    if let Some(old_reference) = old_reference {
        app.assert_database_has(
            "newsletter_delivery_correlations",
            json!({"provider_ref":old_reference}),
        )
        .await;
    }
    if matches!(change, PreIoChange::ReplaceClaim) {
        app.assert_database_has(
            "newsletter_deliveries",
            json!({"campaign_id":campaign,"provider_ref":"replacement-claim","attempts":2}),
        )
        .await;
    }
    if matches!(change, PreIoChange::CancelAutomation | PreIoChange::FailAutomation) {
        // A terminal run must not strand the delivery as pending or become eligible again
        // merely because the sequence is active. Neither case has made a provider attempt.
        assert!(!app::newsletters::delivery::deliver_one_with(&mailer).await?);
        assert!(mailer.messages.lock().unwrap().is_empty());
        app.assert_database_has(
            "newsletter_deliveries",
            json!({"campaign_id":campaign,"state":expected}),
        )
        .await;
    }
    if matches!(change, PreIoChange::PauseAutomation | PreIoChange::Contention) {
        app.assert_database_has(
            "newsletter_deliveries",
            json!({"campaign_id":campaign,"state":"pending","attempts":0,"provider_ref":null,"claimed_at":null}),
        )
        .await;
        assert!(!app::newsletters::delivery::deliver_one_with(&mailer).await?);
        if matches!(change, PreIoChange::PauseAutomation) {
            db::transaction(async move |tx| {
                tx.query("UPDATE newsletter_sequences SET status='active'")
                    .statement()
                    .await?;
                Ok(())
            })
            .await?;
            assert!(app::newsletters::delivery::deliver_one_with(&mailer).await?);
            assert_eq!(mailer.messages.lock().unwrap().len(), 1);
            app.assert_database_has(
                "newsletter_deliveries",
                json!({"campaign_id":campaign,"state":"sent","attempts":1}),
            )
            .await;
        } else {
            // A retry after contention must reauthorize; revoke before the backoff expires.
            db::transaction(async move |tx| {
                tx.query("UPDATE newsletter_subscribers SET status='unsubscribed',unsubscribed_at=1")
                    .statement()
                    .await?;
                Ok(())
            })
            .await?;
            app.travel(31.seconds());
            assert!(app::newsletters::delivery::deliver_one_with(&mailer).await?);
            assert!(mailer.messages.lock().unwrap().is_empty());
            app.assert_database_has(
                "newsletter_deliveries",
                json!({"campaign_id":campaign,"state":"suppressed"}),
            )
            .await;
        }
    }
    Ok(())
}

#[laravel::test]
async fn a_revocation_between_claim_and_final_gate_prevents_io(app: Application) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::OptOut).await
}

#[laravel::test]
async fn renewed_consent_between_claim_and_final_gate_cannot_authorize_old_claim(
    app: Application,
) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::NewGeneration).await
}

#[laravel::test]
async fn a_global_complaint_between_claim_and_final_gate_prevents_io(app: Application) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::Complaint).await
}

#[laravel::test]
async fn a_global_bounce_between_claim_and_final_gate_prevents_io(app: Application) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::Bounce).await
}

#[laravel::test]
async fn a_local_suppression_between_claim_and_final_gate_prevents_io(app: Application) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::LocalSuppression).await
}

#[laravel::test]
async fn a_replaced_claim_cannot_reach_io_or_overwrite_new_claim(app: Application) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::ReplaceClaim).await
}

#[laravel::test]
async fn pausing_automation_before_final_gate_returns_pending_without_io(app: Application) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::PauseAutomation).await
}

#[laravel::test]
async fn cancelling_automation_before_final_gate_suppresses_without_io(app: Application) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::CancelAutomation).await
}

#[laravel::test]
async fn failing_automation_before_final_gate_terminates_without_io(app: Application) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::FailAutomation).await
}

#[laravel::test]
async fn loss_of_sender_verification_before_final_gate_prevents_io(app: Application) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::InvalidSender).await
}

#[laravel::test]
async fn archiving_workspace_before_final_gate_prevents_io(app: Application) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::Archive).await
}

#[laravel::test]
async fn final_gate_contention_returns_known_unsent_attempt_to_pending(app: Application) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::Contention).await
}

#[laravel::test]
async fn skipped_delivery_row_waits_without_false_suppression(app: Application) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::RowContention).await
}

#[laravel::test]
async fn post_gate_revocation_can_commit_while_transport_is_in_flight(app: Application) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::PostGate).await
}

#[laravel::test]
async fn persistent_delivery_row_contention_fails_boundedly_without_resend(app: Application) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::PersistentRowContention).await
}

#[laravel::test]
async fn pre_gate_suppression_keeps_prior_attempt_correlation(app: Application) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::PriorAttemptSuppressed).await
}

#[laravel::test]
async fn missing_automation_is_not_a_contended_or_paused_run(app: Application) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::MissingAutomation).await
}

// A fresh committed database is used for sweep tests, including independently locked rows.
async fn exercise_stale_sweep(app: &Application, campaign: uuid::Uuid, change: PreIoChange) -> laravel::Result<()> {
    app.freeze_time();
    let now = laravel::now().timestamp().as_second();
    let count: i64 = if matches!(change, PreIoChange::SweepBatch) {
        101
    } else {
        6
    };
    db::transaction(async move |tx| {
        tx.query("INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status) SELECT c.workspace_id,c.publication_id,'sweep-'||n||'@example.test','fixture',1,'subscribed' FROM newsletter_campaigns c CROSS JOIN generate_series(1,$2::BIGINT) n WHERE c.id=$1").bind(campaign).bind(count).statement().await?;
        tx.query("INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,publication_id) SELECT c.id,s.id,c.publication_id FROM newsletter_campaigns c JOIN newsletter_subscribers s ON s.publication_id=c.publication_id WHERE c.id=$1 AND s.email LIKE 'sweep-%'").bind(campaign).statement().await?;
        tx.query("UPDATE newsletter_deliveries SET state='sending',claimed_at=$1,attempts=1,provider_ref=s.email,pre_io_claim_ref=s.email FROM newsletter_subscribers s WHERE subscriber_id=s.id").bind(now-301).statement().await?;
        Ok(())
    }).await?;
    let mailer = RecordingMailer::default();
    if matches!(change, PreIoChange::SweepBatch) {
        let database = db::query!("SELECT current_database()")
            .scalar::<String>()
            .await?
            .unwrap();
        let url = session_url(
            app.config().section::<app::config::services::TestDatabaseUrls>(),
            &database,
        )?;
        let locker = direct_postgres_connection(url.as_str()).await?;
        locker
            .batch_execute(
                "BEGIN; SELECT 1 FROM newsletter_deliveries WHERE provider_ref='injected@example.test' FOR UPDATE",
            )
            .await
            .map_err(|e| laravel::Error::msg(e.to_string()))?;
        tokio::time::timeout(
            std::time::Duration::from_secs(5),
            app::newsletters::delivery::dispatch_with(&mailer),
        )
        .await
        .map_err(|_| laravel::Error::msg("sweep waited on locked row"))??;
        assert_eq!(db::query!("SELECT COUNT(*) FROM newsletter_deliveries WHERE state='pending' AND attempts=0 AND provider_ref IS NULL AND pre_io_claim_ref IS NULL AND claimed_at IS NULL").scalar::<i64>().await?,Some(100));
        assert_eq!(
            db::query!("SELECT COUNT(*) FROM newsletter_deliveries WHERE state='sending'")
                .scalar::<i64>()
                .await?,
            Some(2)
        );
        locker
            .batch_execute("COMMIT")
            .await
            .map_err(|e| laravel::Error::msg(e.to_string()))?;
        app::newsletters::delivery::dispatch_with(&mailer).await?;
        assert_eq!(db::query!("SELECT COUNT(*) FROM newsletter_deliveries WHERE state='pending' AND attempts=0 AND provider_ref IS NULL AND pre_io_claim_ref IS NULL AND claimed_at IS NULL").scalar::<i64>().await?,Some(102));
    } else {
        // Explicit marker must match exact ref and never override provider or reconciliation evidence.
        db::transaction(async move |tx| {
            for sql in [
                "UPDATE newsletter_deliveries SET pre_io_claim_ref=NULL WHERE provider_ref='sweep-1@example.test'", // legacy writer
                "UPDATE newsletter_deliveries SET pre_io_claim_ref='older-ref' WHERE provider_ref='sweep-2@example.test'", // mixed/old writer
                "INSERT INTO newsletter_delivery_correlations(provider_ref,recipient_encrypted) VALUES('sweep-3@example.test','synthetic')", // conflicting gate witness
                "UPDATE newsletter_deliveries SET provider_message_id='synthetic-receipt' WHERE provider_ref='sweep-4@example.test'", // provider evidence
                "UPDATE newsletter_deliveries SET reconciliation_checked_at=1 WHERE provider_ref='sweep-5@example.test'", // prior reconciliation evidence
                "UPDATE newsletter_deliveries SET state='uncertain' WHERE provider_ref='sweep-6@example.test'", // never auto retry existing uncertain
            ] {
                tx.query(sql).statement().await?;
            }
            Ok(())
        })
        .await?;
        app::newsletters::delivery::dispatch_with(&mailer).await?;
        assert_eq!(db::query!("SELECT COUNT(*) FROM newsletter_deliveries WHERE state='pending' AND attempts=0 AND provider_ref IS NULL AND pre_io_claim_ref IS NULL AND claimed_at IS NULL").scalar::<i64>().await?,Some(1));
        assert_eq!(db::query!("SELECT COUNT(*) FROM newsletter_deliveries WHERE state='uncertain' AND attempts=1 AND provider_ref IS NOT NULL").scalar::<i64>().await?,Some(6));
        assert_eq!(db::table("newsletter_delivery_correlations").count().await?, 1);
        app.assert_database_has("newsletter_deliveries", json!({"provider_ref":"sweep-6@example.test","pre_io_claim_ref":"sweep-6@example.test","state":"uncertain"})).await;
    }
    assert!(mailer.messages.lock().unwrap().is_empty());
    Ok(())
}

#[laravel::test]
async fn expired_before_gate_requeues_and_invalidates_original_claim(app: Application) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::ExpiredBeforeGate).await
}

#[laravel::test]
async fn stale_sweep_is_bounded_and_skips_independently_locked_rows(app: Application) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::SweepBatch).await
}

#[laravel::test]
async fn stale_sweep_requires_explicit_matching_marker_and_no_provider_evidence(
    app: Application,
) -> laravel::Result<()> {
    final_delivery_barrier(&app, PreIoChange::SweepEvidence).await
}

#[path = "../database/migrations/2026_12_30_050000_newsletter_pre_io_claim_marker.rs"]
mod pre_io_marker_migration;

#[laravel::test]
async fn pre_io_marker_migration_never_backfills_legacy_claims(app: Application) -> laravel::Result<()> {
    let campaign = queue_test_campaign(&app).await?;
    db::transaction(async move |tx| {
        tx.query("ALTER TABLE newsletter_deliveries DROP COLUMN pre_io_claim_ref")
            .statement()
            .await?;
        tx.query(
            "UPDATE newsletter_deliveries SET state='sending',provider_ref='legacy-claim',attempts=1,claimed_at=1",
        )
        .statement()
        .await?;
        pre_io_marker_migration::migrate(tx).await?;
        let row = tx
            .query("SELECT pre_io_claim_ref,provider_ref,state FROM newsletter_deliveries WHERE campaign_id=$1")
            .bind(campaign)
            .select_one()
            .await?
            .unwrap();
        assert_eq!(row.try_get::<Option<String>>("pre_io_claim_ref")?, None);
        assert_eq!(row.try_get::<String>("provider_ref")?, "legacy-claim");
        assert_eq!(row.try_get::<String>("state")?, "sending");
        Ok(())
    })
    .await
}
