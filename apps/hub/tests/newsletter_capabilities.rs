use app::{models::User, newsletters::unsubscribe, routes::web::urls};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use laravel::{
    db::{self, col},
    prelude::*,
    testing::prelude::*,
};
use serde_json::json;

const LINK_TTL_SECONDS: i64 = 365 * 24 * 60 * 60;

async fn workspace_with_subscriber(
    app: &Application,
    name: &str,
    email: &str,
) -> laravel::Result<(uuid::Uuid, uuid::Uuid)> {
    let owner = User::factory().create().await?;
    app.post(urls::create_workspace()?)
        .acting_as(&owner)
        .json(json!({"name": name}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq(name))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    app.post(urls::newsletter_subscribers(workspace)?)
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([
            ("email", email),
            ("consent_source", "Signup form"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    let subscriber = db::table("newsletter_subscribers")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    Ok((workspace, subscriber))
}

fn token_claims(token: &str) -> laravel::Result<serde_json::Value> {
    let decoded = URL_SAFE_NO_PAD
        .decode(token)
        .map_err(|_| laravel::Error::msg("bad token"))?;
    let encrypted = String::from_utf8(decoded).map_err(|_| laravel::Error::msg("bad token"))?;
    laravel::crypt::decrypt(&encrypted)
}

fn expired_token(workspace: uuid::Uuid, subscriber: uuid::Uuid) -> laravel::Result<String> {
    let now = laravel::now().timestamp().as_second();
    let encrypted = laravel::crypt::encrypt(json!({
        "workspace": workspace,
        "subscriber": subscriber,
        "expires_at": now - 1,
    }))?;
    Ok(URL_SAFE_NO_PAD.encode(encrypted))
}

#[laravel::test]
async fn unsubscribe_links_expire_after_a_year(app: Application) -> laravel::Result<()> {
    let (workspace, subscriber) =
        workspace_with_subscriber(&app, "Unsubscribe link expiry", "year@example.test").await?;

    let token = unsubscribe::link_token(workspace, subscriber, 0)?;
    let claims = token_claims(&token)?;
    let expires_at = claims["expires_at"].as_i64().expect("the link carries an expiry");
    let now = laravel::now().timestamp().as_second();

    assert!(
        (LINK_TTL_SECONDS - 5..=LINK_TTL_SECONDS).contains(&(expires_at - now)),
        "expected a one year window, got {} seconds",
        expires_at - now
    );
    Ok(())
}

#[laravel::test]
async fn expired_unsubscribe_links_are_rejected_and_reported(app: Application) -> laravel::Result<()> {
    let (workspace, subscriber) =
        workspace_with_subscriber(&app, "Expired unsubscribe link", "expired@example.test").await?;
    let token = expired_token(workspace, subscriber)?;

    app.get(urls::newsletter_unsubscribe_form(&token)?)
        .await
        .assert_inertia()
        .component("NewsletterUnsubscribe")
        .equals("expired", true);
    app.post(urls::newsletter_unsubscribe(&token)?).await.assert_not_found();
    app.assert_database_has(
        "newsletter_subscribers",
        json!({"id": subscriber, "status": "subscribed"}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn fresh_unsubscribe_links_still_unsubscribe_the_contact(app: Application) -> laravel::Result<()> {
    let (workspace, subscriber) =
        workspace_with_subscriber(&app, "Fresh unsubscribe link", "fresh@example.test").await?;
    let token = unsubscribe::link_token(workspace, subscriber, 0)?;

    app.get(urls::newsletter_unsubscribe_form(&token)?)
        .await
        .assert_inertia()
        .component("NewsletterUnsubscribe")
        .equals("expired", false);
    app.post(urls::newsletter_unsubscribe(&token)?).await.assert_redirect();
    app.assert_database_has(
        "newsletter_subscribers",
        json!({"id": subscriber, "status": "unsubscribed"}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn migrated_unsubscribe_links_require_the_original_pair_and_expiry(app: Application) -> laravel::Result<()> {
    let (workspace, subscriber) = workspace_with_subscriber(&app, "Legacy", "legacy@example.test").await?;
    db::transaction(async move |tx| {
        tx.query(
            "INSERT INTO newsletter_legacy_unsubscribe(legacy_workspace,legacy_subscriber,workspace_id,subscriber_id)
                  VALUES(10,20,$1,$2)",
        )
        .bind(workspace)
        .bind(subscriber)
        .statement()
        .await?;
        Ok(())
    })
    .await?;
    let now = laravel::now().timestamp().as_second();
    for (old_workspace, expiry) in [(11, now + 60), (10, now - 1), (10, now + 60)] {
        let encrypted = laravel::crypt::encrypt(json!({
            "workspace": old_workspace, "subscriber": 20, "expires_at": expiry,
        }))?;
        let token = URL_SAFE_NO_PAD.encode(encrypted);
        let response = app.post(urls::newsletter_unsubscribe(&token)?).await;
        if old_workspace == 10 && expiry > now {
            response.assert_redirect();
        } else {
            response.assert_not_found();
        }
    }
    app.assert_database_has(
        "newsletter_subscribers",
        json!({"id": subscriber, "status": "unsubscribed"}),
    )
    .await;
    Ok(())
}
