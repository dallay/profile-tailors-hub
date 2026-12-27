//! Helpers shared by the newsletter feature tests: a workspace with an owner, a member and two
//! publications, consented subscribers, the send review, and rollback refusals.
// Each test file uses a subset of these helpers.
#![allow(dead_code)]

use app::models::User;
use laravel::{
    db::{self, col, values},
    testing::prelude::*,
};

pub struct Fixture {
    pub owner: User,
    pub member: User,
    pub workspace: uuid::Uuid,
    pub main: uuid::Uuid,
    pub second: uuid::Uuid,
}

pub async fn fixture(app: &Application, name: &str) -> laravel::Result<Fixture> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({ "name": name }))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq(name))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("workspace");
    let member = User::factory().create().await?;
    db::table("workspace_memberships")
        .insert(values! { workspace_id: workspace, user_id: member.id, role: "member" })
        .await?;
    for publication in ["Main letter", "Second letter"] {
        app.post(format!("/w/{workspace}/newsletters/publications"))
            .acting_as(&owner)
            .header("X-Inertia", "true")
            .form([("name", publication)])
            .await
            .assert_redirect();
    }
    let publication = async |name: &str| -> laravel::Result<uuid::Uuid> {
        Ok(db::table("newsletter_publications")
            .filter(col("workspace_id").eq(workspace))
            .filter(col("name").eq(name))
            .value::<uuid::Uuid>("id")
            .await?
            .expect("publication"))
    };
    let main = publication("Main letter").await?;
    let second = publication("Second letter").await?;
    Ok(Fixture {
        owner,
        member,
        workspace,
        main,
        second,
    })
}

/// Adds a confirmed subscriber the way an owner does, with consent evidence.
pub async fn subscribe(app: &Application, owner: &User, workspace: uuid::Uuid, publication: uuid::Uuid, email: &str) {
    app.post(format!(
        "/w/{workspace}/newsletters/subscribers?publicationId={publication}"
    ))
    .acting_as(owner)
    .header("X-Inertia", "true")
    .form([
        ("email", email),
        ("consent_source", "Synthetic signup"),
        ("confirmed", "true"),
    ])
    .await
    .assert_redirect();
}

/// The review token the send page gives `user` for this draft; members get none.
pub async fn review_token(
    app: &Application,
    user: &User,
    workspace: uuid::Uuid,
    campaign: uuid::Uuid,
) -> Option<String> {
    let response = app
        .get(format!("/w/{workspace}/newsletters/campaigns/{campaign}/review"))
        .acting_as(user)
        .await;
    response.assert_ok();
    response
        .assert_inertia()
        .prop("review.token")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
}

/// What the review page posts when the owner acknowledges and sends.
pub fn confirmation(revision: i64, token: &str) -> serde_json::Value {
    json!({ "revision": revision, "review": token, "acknowledged": true })
}

/// Reviews the draft as `owner` and confirms it, as the review page does.
pub async fn review_and_send(
    app: &Application,
    owner: &User,
    workspace: uuid::Uuid,
    publication: uuid::Uuid,
    campaign: uuid::Uuid,
    revision: i64,
) {
    let token = review_token(app, owner, workspace, campaign)
        .await
        .expect("an owner gets a review token");
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns/{campaign}/send?publicationId={publication}"
    ))
    .acting_as(owner)
    .json(confirmation(revision, &token))
    .await
    .assert_redirect();
}

/// Runs a rollback inside an abandoned transaction and returns why it refused. `forget_later`
/// removes later migrations, which only that transaction sees.
pub async fn refused_rollback(forget_later: &'static str, rollback: &'static str, prepare: &'static str) -> String {
    let outcome = db::transaction(async move |tx| {
        tx.query(forget_later).statement().await?;
        if !prepare.is_empty() {
            tx.query(prepare).statement().await?;
        }
        tx.query(rollback).statement().await?;
        Err::<(), _>(laravel::Error::msg("the rollback ran"))
    })
    .await;
    let error = outcome.expect_err("abandoned").to_string();
    error.split(" (Connection:").next().unwrap_or_default().to_owned()
}
