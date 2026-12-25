//! RFC 8058 one-click unsubscribe: the headers an issue carries, the POST a mail client sends
//! without a session or CSRF token, and the confirmation page that never changes anything.
mod newsletter_support;

use app::newsletters::unsubscribe::{Grant, link_token};
use app::routes::web::urls;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use laravel::db::{self, col};
use laravel::testing::prelude::*;
use newsletter_support::{fixture, review_and_send, subscribe};

const ONE_CLICK: (&str, &str) = ("List-Unsubscribe", "One-Click");

fn secure_app() -> Application {
    app::testing::configure()
        .with_env("APP_URL", "https://hub.example.test")
        .create()
}

fn plain_app() -> Application {
    app::testing::configure()
        .with_env("APP_URL", "http://hub.example.test")
        .create()
}

async fn subscriber(email: &str) -> laravel::Result<uuid::Uuid> {
    Ok(db::table("newsletter_subscribers")
        .filter(col("email").eq(email))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("subscriber"))
}

async fn status(id: uuid::Uuid) -> laravel::Result<Option<String>> {
    db::table("newsletter_subscribers")
        .filter(col("id").eq(id))
        .value::<String>("status")
        .await
}

async fn unsubscribed_at(id: uuid::Uuid) -> laravel::Result<Option<i64>> {
    Ok(db::table("newsletter_subscribers")
        .filter(col("id").eq(id))
        .value::<Option<i64>>("unsubscribed_at")
        .await?
        .flatten())
}

async fn unsubscribe_events(workspace: uuid::Uuid) -> laravel::Result<i64> {
    db::transaction(async move |tx| {
        let row = tx
            .query("SELECT COUNT(*) AS total FROM outbox_events WHERE stream_id=$1 AND payload->>'action'='subscriber_unsubscribed'")
            .bind(format!("workspace:{workspace}"))
            .select_one()
            .await?
            .expect("count");
        row.try_get::<i64>("total")
    })
    .await
}

/// What a mail client sends: a form POST with only the one-click field, from another site, with
/// no cookie and no CSRF token.
async fn one_click(app: &Application, token: &str) -> laravel::testing::TestResponse {
    app.post(urls::newsletter_unsubscribe(token).expect("unsubscribe url"))
        .header("sec-fetch-site", "cross-site")
        .header("origin", "https://mail.example.test")
        .form([ONE_CLICK])
        .await
}

/// Sends one issue to `email` in a fresh workspace and returns what the mailer received.
async fn deliver_issue(
    app: &Application,
    email: &str,
) -> laravel::Result<laravel::mail::SentEmail<laravel::mail::Message>> {
    let fixture = fixture(app, "One-click letters").await?;
    subscribe(app, &fixture.owner, fixture.workspace, fixture.main, email).await;
    app.post(format!(
        "/w/{}/newsletters/campaigns?publicationId={}",
        fixture.workspace, fixture.main
    ))
    .acting_as(&fixture.owner)
    .header("X-Inertia", "true")
    .form([("subject", "Synthetic issue"), ("body", "Synthetic body.")])
    .await
    .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("publication_id").eq(fixture.main))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("campaign");
    review_and_send(app, &fixture.owner, fixture.workspace, fixture.main, campaign, 1).await;
    let mail = laravel::mail::fake();
    app::newsletters::infrastructure::dispatch().await?;
    mail.assert_sent_times::<laravel::mail::Message>(1);
    Ok(mail.sent::<laravel::mail::Message>().remove(0))
}

fn header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
}

#[laravel::test(app = secure_app)]
async fn an_issue_over_https_carries_both_one_click_headers(app: Application) -> laravel::Result<()> {
    let sent = deliver_issue(&app, "reader@example.test").await?;
    let headers = sent.headers();
    let list = header(headers, "List-Unsubscribe").expect("List-Unsubscribe");
    assert!(
        list.starts_with("<https://hub.example.test/newsletters/unsubscribe/") && list.ends_with('>'),
        "one HTTPS URI in angle brackets: {list}"
    );
    assert_eq!(
        header(headers, "List-Unsubscribe-Post"),
        Some("List-Unsubscribe=One-Click")
    );
    let link = list.trim_start_matches('<').trim_end_matches('>');
    assert!(
        sent.text()
            .is_some_and(|text| text.contains(&format!("Unsubscribe: {link}"))),
        "the body keeps the same human link"
    );

    // The header link itself unsubscribes the reader when a mail client posts to it.
    let token = link.rsplit('/').next().expect("token");
    let reader = subscriber("reader@example.test").await?;
    one_click(&app, token).await.assert_ok();
    assert_eq!(status(reader).await?.as_deref(), Some("unsubscribed"));
    Ok(())
}

#[laravel::test(app = plain_app)]
async fn an_issue_without_https_omits_the_one_click_header(app: Application) -> laravel::Result<()> {
    let sent = deliver_issue(&app, "plain@example.test").await?;
    let headers = sent.headers();
    assert!(
        header(headers, "List-Unsubscribe").is_some_and(|value| value.starts_with("<http://")),
        "the human link stays"
    );
    // RFC 8058 requires an HTTPS URI, so a plain HTTP address never claims one-click support.
    assert_eq!(header(headers, "List-Unsubscribe-Post"), None);
    Ok(())
}

#[laravel::test]
async fn a_mail_client_unsubscribes_with_one_post_and_no_session(app: Application) -> laravel::Result<()> {
    let fixture = fixture(&app, "One-click post").await?;
    subscribe(
        &app,
        &fixture.owner,
        fixture.workspace,
        fixture.main,
        "post@example.test",
    )
    .await;
    let reader = subscriber("post@example.test").await?;
    let token = link_token(fixture.workspace, reader)?;

    let response = one_click(&app, &token).await;
    response.assert_ok();
    response.assert_header("cache-control", "no-store");
    assert_eq!(status(reader).await?.as_deref(), Some("unsubscribed"));
    assert_eq!(unsubscribe_events(fixture.workspace).await?, 1);
    Ok(())
}

#[laravel::test]
async fn opening_the_link_never_unsubscribes_anyone(app: Application) -> laravel::Result<()> {
    let fixture = fixture(&app, "Link scanners").await?;
    subscribe(
        &app,
        &fixture.owner,
        fixture.workspace,
        fixture.main,
        "scanned@example.test",
    )
    .await;
    let reader = subscriber("scanned@example.test").await?;
    let token = link_token(fixture.workspace, reader)?;
    let page = urls::newsletter_unsubscribe_form(&token)?;
    for _ in 0..3 {
        app.get(&page)
            .header("user-agent", "Synthetic link scanner")
            .header("sec-fetch-site", "cross-site")
            .await
            .assert_ok()
            .assert_inertia()
            .component("NewsletterUnsubscribe");
    }
    assert_eq!(status(reader).await?.as_deref(), Some("subscribed"));
    assert_eq!(unsubscribe_events(fixture.workspace).await?, 0);
    Ok(())
}

#[laravel::test]
async fn repeating_the_post_changes_nothing_more(app: Application) -> laravel::Result<()> {
    let fixture = fixture(&app, "Repeated posts").await?;
    subscribe(
        &app,
        &fixture.owner,
        fixture.workspace,
        fixture.main,
        "twice@example.test",
    )
    .await;
    let reader = subscriber("twice@example.test").await?;
    let token = link_token(fixture.workspace, reader)?;
    one_click(&app, &token).await.assert_ok();
    assert!(unsubscribed_at(reader).await?.is_some());
    // A known older time, so a repeat that rewrote it would show even within the same second.
    let first = 1_000_000_000_i64;
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_subscribers SET unsubscribed_at=$1 WHERE id=$2")
            .bind(first)
            .bind(reader)
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    one_click(&app, &token).await.assert_ok();
    // The human form on the confirmation page is the same request with a session.
    app.post(urls::newsletter_unsubscribe(&token)?)
        .header("X-Inertia", "true")
        .await
        .assert_redirect();
    assert_eq!(unsubscribed_at(reader).await?, Some(first));
    assert_eq!(unsubscribe_events(fixture.workspace).await?, 1);
    Ok(())
}

#[laravel::test]
async fn forged_expired_and_foreign_links_change_nothing(app: Application) -> laravel::Result<()> {
    let fixture = fixture(&app, "Refused links").await?;
    subscribe(
        &app,
        &fixture.owner,
        fixture.workspace,
        fixture.main,
        "kept@example.test",
    )
    .await;
    let reader = subscriber("kept@example.test").await?;
    let other = newsletter_support::fixture(&app, "Other refused links").await?;
    subscribe(&app, &other.owner, other.workspace, other.main, "other@example.test").await;
    let outsider = subscriber("other@example.test").await?;

    let sealed =
        |grant: Grant| -> laravel::Result<String> { Ok(URL_SAFE_NO_PAD.encode(laravel::crypt::encrypt(grant)?)) };
    let now = laravel::now().timestamp().as_second();
    let valid = link_token(fixture.workspace, reader)?;
    let mut tampered = valid.clone().into_bytes();
    let middle = tampered.len() / 2;
    tampered[middle] = if tampered[middle] == b'A' { b'B' } else { b'A' };
    let refused = [
        "forged-token".to_owned(),
        String::from_utf8(tampered).expect("ascii token"),
        sealed(Grant {
            workspace: fixture.workspace,
            subscriber: reader,
            expires_at: now - 1,
        })?,
        // A subscriber from another workspace, named under this workspace's id.
        sealed(Grant {
            workspace: fixture.workspace,
            subscriber: outsider,
            expires_at: now + 60,
        })?,
        sealed(Grant {
            workspace: other.workspace,
            subscriber: reader,
            expires_at: now + 60,
        })?,
    ];
    for token in &refused {
        one_click(&app, token).await.assert_not_found();
    }
    assert_eq!(status(reader).await?.as_deref(), Some("subscribed"));
    assert_eq!(status(outsider).await?.as_deref(), Some("subscribed"));
    assert_eq!(unsubscribe_events(fixture.workspace).await?, 0);
    assert_eq!(unsubscribe_events(other.workspace).await?, 0);
    Ok(())
}

#[laravel::test]
async fn one_mail_provider_address_can_unsubscribe_many_readers(app: Application) -> laravel::Result<()> {
    let fixture = fixture(&app, "Shared provider address").await?;
    // The limit refills one request every three seconds; a stopped clock keeps the boundary exact.
    app.freeze_time();
    let mut tokens = Vec::new();
    for index in 0..25 {
        let email = format!("reader{index}@example.test");
        subscribe(&app, &fixture.owner, fixture.workspace, fixture.main, &email).await;
        tokens.push(link_token(fixture.workspace, subscriber(&email).await?)?);
    }
    // Every request comes from the same address, as a mail provider's posts do.
    for token in &tokens {
        one_click(&app, token).await.assert_ok();
    }
    assert_eq!(unsubscribe_events(fixture.workspace).await?, 25);

    // One link is still limited, and so are guesses from one address.
    for _ in 0..19 {
        one_click(&app, &tokens[0]).await.assert_ok();
    }
    one_click(&app, &tokens[0]).await.assert_status(429);
    app.travel(3.seconds());
    one_click(&app, &tokens[0]).await.assert_ok();
    one_click(&app, &tokens[0]).await.assert_status(429);
    for attempt in 0..20 {
        one_click(&app, &format!("guess-{attempt}")).await.assert_not_found();
    }
    one_click(&app, "guess-final").await.assert_status(429);
    Ok(())
}

#[laravel::test]
async fn a_multipart_one_click_post_unsubscribes_without_a_redirect(app: Application) -> laravel::Result<()> {
    let fixture = fixture(&app, "Multipart one-click").await?;
    subscribe(
        &app,
        &fixture.owner,
        fixture.workspace,
        fixture.main,
        "multipart@example.test",
    )
    .await;
    let reader = subscriber("multipart@example.test").await?;
    let token = link_token(fixture.workspace, reader)?;
    // RFC 8058 asks mail clients to prefer multipart/form-data, and forbids answering with a redirect.
    let body = "--synthetic\r\nContent-Disposition: form-data; name=\"List-Unsubscribe\"\r\n\r\nOne-Click\r\n--synthetic--\r\n";
    app.post(urls::newsletter_unsubscribe(&token)?)
        .header("sec-fetch-site", "cross-site")
        .header("content-type", "multipart/form-data; boundary=synthetic")
        .body(body)
        .await
        .assert_ok();
    assert_eq!(status(reader).await?.as_deref(), Some("unsubscribed"));
    Ok(())
}

/// Seals a link from the old product, which named the workspace and subscriber by number.
fn legacy_token(workspace: i64, subscriber: i64) -> laravel::Result<String> {
    let expires_at = laravel::now().timestamp().as_second() + 3600;
    Ok(URL_SAFE_NO_PAD.encode(laravel::crypt::encrypt(json!({
        "workspace": workspace,
        "subscriber": subscriber,
        "expires_at": expires_at,
    }))?))
}

#[laravel::test]
async fn a_migrated_readers_old_and_new_links_share_one_allowance(app: Application) -> laravel::Result<()> {
    let fixture = fixture(&app, "Migrated reader").await?;
    subscribe(
        &app,
        &fixture.owner,
        fixture.workspace,
        fixture.main,
        "migrated@example.test",
    )
    .await;
    let reader = subscriber("migrated@example.test").await?;
    let workspace = fixture.workspace;
    db::transaction(async move |tx| {
        tx.query("INSERT INTO newsletter_legacy_unsubscribe(legacy_workspace,legacy_subscriber,subscriber_id,workspace_id) VALUES(7001,9001,$1,$2)")
            .bind(reader)
            .bind(workspace)
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    app.freeze_time();
    let current = link_token(fixture.workspace, reader)?;
    let legacy = legacy_token(7001, 9001)?;
    for _ in 0..10 {
        one_click(&app, &current).await.assert_ok();
        one_click(&app, &legacy).await.assert_ok();
    }
    one_click(&app, &legacy).await.assert_status(429);
    one_click(&app, &current).await.assert_status(429);
    assert_eq!(status(reader).await?.as_deref(), Some("unsubscribed"));
    assert_eq!(unsubscribe_events(fixture.workspace).await?, 1);
    Ok(())
}

#[laravel::test]
async fn links_without_a_reader_in_their_workspace_count_against_the_address(app: Application) -> laravel::Result<()> {
    let fixture = fixture(&app, "Readerless links").await?;
    subscribe(
        &app,
        &fixture.owner,
        fixture.workspace,
        fixture.main,
        "inside@example.test",
    )
    .await;
    let other = newsletter_support::fixture(&app, "Readerless other").await?;
    subscribe(&app, &other.owner, other.workspace, other.main, "outside@example.test").await;
    let inside = subscriber("inside@example.test").await?;
    let outside = subscriber("outside@example.test").await?;
    app.freeze_time();
    // Sealed links whose reader isn't in the named workspace, or whose old ids map to no one,
    // share one counter for the address, as unreadable links do.
    let readerless = [
        link_token(fixture.workspace, outside)?,
        link_token(other.workspace, inside)?,
        legacy_token(7002, 9002)?,
        "unreadable".to_owned(),
    ];
    for attempt in 0..20 {
        one_click(&app, &readerless[attempt % readerless.len()])
            .await
            .assert_not_found();
    }
    one_click(&app, &readerless[0]).await.assert_status(429);
    // A real reader's link is counted on its own and still works from that address.
    one_click(&app, &link_token(fixture.workspace, inside)?)
        .await
        .assert_ok();
    assert_eq!(status(outside).await?.as_deref(), Some("subscribed"));
    assert_eq!(unsubscribe_events(other.workspace).await?, 0);
    Ok(())
}

#[laravel::test]
async fn a_link_is_limited_before_its_reader_is_looked_up(app: Application) -> laravel::Result<()> {
    let fixture = fixture(&app, "Lookup limit").await?;
    subscribe(
        &app,
        &fixture.owner,
        fixture.workspace,
        fixture.main,
        "lookup@example.test",
    )
    .await;
    let reader = subscriber("lookup@example.test").await?;
    let workspace = fixture.workspace;
    let mapping = async |sql: &'static str| -> laravel::Result<()> {
        db::transaction(async move |tx| {
            tx.query(sql).bind(reader).bind(workspace).statement().await?;
            Ok(())
        })
        .await
    };
    mapping("INSERT INTO newsletter_legacy_unsubscribe(legacy_workspace,legacy_subscriber,subscriber_id,workspace_id) VALUES(7003,9003,$1,$2)").await?;
    app.freeze_time();
    let legacy = legacy_token(7003, 9003)?;
    for _ in 0..20 {
        one_click(&app, &legacy).await.assert_ok();
    }
    // With the mapping gone, a lookup would find no reader and fall through to the handler's 404.
    // A 429 shows the link was refused before any lookup ran.
    mapping("DELETE FROM newsletter_legacy_unsubscribe WHERE subscriber_id=$1 AND workspace_id=$2").await?;
    one_click(&app, &legacy).await.assert_status(429);
    Ok(())
}

#[laravel::test]
async fn a_percent_encoded_link_counts_against_its_reader(app: Application) -> laravel::Result<()> {
    let fixture = fixture(&app, "Encoded link").await?;
    subscribe(
        &app,
        &fixture.owner,
        fixture.workspace,
        fixture.main,
        "encoded@example.test",
    )
    .await;
    let reader = subscriber("encoded@example.test").await?;
    app.freeze_time();
    let token = link_token(fixture.workspace, reader)?;
    // The same link with its first character escaped, as some mail clients send it.
    let first = token.as_bytes()[0];
    let encoded = format!("%{first:02X}{}", &token[1..]);
    for _ in 0..20 {
        app.post(format!("/newsletters/unsubscribe/{encoded}"))
            .header("sec-fetch-site", "cross-site")
            .form([ONE_CLICK])
            .await
            .assert_ok();
    }
    one_click(&app, &token).await.assert_status(429);
    assert_eq!(status(reader).await?.as_deref(), Some("unsubscribed"));
    Ok(())
}
