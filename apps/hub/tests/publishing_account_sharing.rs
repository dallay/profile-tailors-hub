//! Step 5b of `docs/architecture/social-ownership-and-accounts.md`: a post goes out through an
//! account. A private account carries only what its connector wrote; a shared account is an
//! owner's, and a member's once an owner turns `members_can_publish` on. Whoever scheduled a post
//! must still be allowed to send it when the worker claims it, and a refusal never reaches the
//! provider. A member shares their own account only by asking an owner (step 5b-2).

mod support;

use app::{models::User, publishing::worker};
use laravel::{
    db::{self, col, values},
    http::StatusCode,
    testing::prelude::*,
};
use support::create_workspace;

struct Team {
    workspace: uuid::Uuid,
    owner: User,
    member: User,
    /// The owner of another workspace.
    outsider: User,
    elsewhere: uuid::Uuid,
}

async fn team(app: &Application, name: &str) -> laravel::Result<Team> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let workspace = create_workspace(app, &owner, name).await?;
    let elsewhere = create_workspace(app, &outsider, &format!("{name} elsewhere")).await?;
    db::table("workspace_memberships")
        .insert(values! { workspace_id: workspace, user_id: member.id, role: "member" })
        .await?;
    for (user, space) in [(&owner, workspace), (&member, workspace), (&outsider, elsewhere)] {
        app.post(format!("/w/{space}/publishing/connect"))
            .acting_as(user)
            .json(json!({}))
            .await
            .assert_ok();
    }
    Ok(Team {
        workspace,
        owner,
        member,
        outsider,
        elsewhere,
    })
}

async fn account_of(user: &User, workspace: uuid::Uuid) -> laravel::Result<uuid::Uuid> {
    Ok(db::table("social_accounts")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("connected_by").eq(user.id))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("account"))
}

fn account_path(workspace: uuid::Uuid, account: uuid::Uuid) -> String {
    format!("/w/{workspace}/publishing/accounts/{account}")
}

async fn share(app: &Application, user: &User, workspace: uuid::Uuid, account: uuid::Uuid) -> StatusCode {
    app.post(format!("{}/shares", account_path(workspace, account)))
        .acting_as(user)
        .json(json!({}))
        .await
        .status()
}

async fn switch(app: &Application, user: &User, workspace: uuid::Uuid, account: uuid::Uuid, on: bool) -> StatusCode {
    app.post(account_path(workspace, account))
        .acting_as(user)
        .json(json!({"members_can_publish":on}))
        .await
        .status()
}

/// A shared account connected by the owner, with the switch as given.
async fn shared_account(app: &Application, team: &Team, members_can_publish: bool) -> laravel::Result<uuid::Uuid> {
    let account = account_of(&team.owner, team.workspace).await?;
    assert_eq!(share(app, &team.owner, team.workspace, account).await, StatusCode::OK);
    if members_can_publish {
        assert_eq!(
            switch(app, &team.owner, team.workspace, account, true).await,
            StatusCode::OK
        );
    }
    Ok(account)
}

/// Saves a fresh shared draft by `user` and returns it with its revision.
async fn draft(app: &Application, user: &User, workspace: uuid::Uuid, key: &str) -> laravel::Result<(uuid::Uuid, i64)> {
    app.post(format!("/w/{workspace}/publishing/posts"))
        .acting_as(user)
        .json(json!({"request_key":key,"action":"save","body":format!("Draft {key}")}))
        .await
        .assert_ok();
    let post = db::table("posts").filter(col("request_key").eq(key));
    Ok((
        post.clone().value::<uuid::Uuid>("id").await?.expect("post"),
        post.value::<i64>("revision").await?.expect("revision"),
    ))
}

async fn revision(post: uuid::Uuid) -> laravel::Result<i64> {
    Ok(db::table("posts")
        .filter(col("id").eq(post))
        .value::<i64>("revision")
        .await?
        .expect("revision"))
}

/// Asks to `action` ("schedule" or "queue") the post through `account` as `user`.
async fn send(
    app: &Application,
    user: &User,
    workspace: uuid::Uuid,
    post: uuid::Uuid,
    action: &str,
    account: Option<uuid::Uuid>,
) -> laravel::Result<StatusCode> {
    Ok(app
        .post(format!("/w/{workspace}/publishing/posts"))
        .acting_as(user)
        .json(json!({
            "action":action,"id":post,"revision":revision(post).await?,"body":"Going out",
            "due":laravel::now().timestamp().as_second() + 60,"zone":"UTC",
            "driver":"simulated","expected_delivery_target":"simulated","account":account
        }))
        .await
        .status())
}

/// Every day at 09:00 and 10:00 UTC.
fn daily_slots(account: Option<uuid::Uuid>) -> serde_json::Value {
    let slots: Vec<_> = (1..=7)
        .flat_map(|weekday| {
            [
                json!({"weekday":weekday,"local_time":"09:00"}),
                json!({"weekday":weekday,"local_time":"10:00"}),
            ]
        })
        .collect();
    json!({"account":account,"time_zone":"UTC","enabled":true,"slots":slots})
}

async fn save_schedule(app: &Application, user: &User, workspace: uuid::Uuid, input: serde_json::Value) -> StatusCode {
    app.post(format!("/w/{workspace}/publishing/schedule?network=linkedin"))
        .acting_as(user)
        .json(input)
        .await
        .status()
}

async fn due_at(post: uuid::Uuid) -> laravel::Result<i64> {
    Ok(db::table("publications")
        .filter(col("post_id").eq(post))
        .value::<i64>("due_at")
        .await?
        .expect("due"))
}

#[laravel::test]
async fn members_publish_through_a_shared_account_only_once_an_owner_allows_it(
    app: Application,
) -> laravel::Result<()> {
    let team = team(&app, "Switch").await?;
    let account = shared_account(&app, &team, false).await?;
    let (post, _) = draft(&app, &team.member, team.workspace, "member-post").await?;

    assert_eq!(
        send(&app, &team.member, team.workspace, post, "schedule", Some(account)).await?,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        switch(&app, &team.owner, team.workspace, account, true).await,
        StatusCode::OK
    );
    assert_eq!(
        send(&app, &team.member, team.workspace, post, "schedule", Some(account)).await?,
        StatusCode::OK
    );
    app.assert_database_has(
        "publications",
        json!({"post_id":post,"state":"scheduled","account_id":account,"scheduled_by":team.member.id}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn a_private_account_carries_only_what_its_connector_wrote(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Personal profiles").await?;
    let (members, _) = draft(&app, &team.member, team.workspace, "members").await?;
    let owners_account = account_of(&team.owner, team.workspace).await?;
    let members_account = account_of(&team.member, team.workspace).await?;

    // The owner may not put a member's draft on the owner's own profile, nor use the member's.
    assert_eq!(
        send(
            &app,
            &team.owner,
            team.workspace,
            members,
            "schedule",
            Some(owners_account)
        )
        .await?,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        send(
            &app,
            &team.owner,
            team.workspace,
            members,
            "schedule",
            Some(members_account)
        )
        .await?,
        StatusCode::NOT_FOUND
    );
    // Through a shared account, the owner may send it.
    let shared = shared_account(&app, &team, false).await?;
    assert_eq!(
        send(&app, &team.owner, team.workspace, members, "schedule", Some(shared)).await?,
        StatusCode::OK
    );
    Ok(())
}

#[laravel::test]
async fn only_owners_control_a_shared_account_and_its_connector_may_always_disconnect(
    app: Application,
) -> laravel::Result<()> {
    let team = team(&app, "Controls").await?;
    let members_account = account_of(&team.member, team.workspace).await?;
    // A member's share only asks; the account stays theirs until an owner approves.
    assert_eq!(
        share(&app, &team.member, team.workspace, members_account).await,
        StatusCode::OK
    );
    app.assert_database_has("social_accounts", json!({"id":members_account,"visibility":"private"}))
        .await;
    let account = shared_account(&app, &team, true).await?;
    // The shared account no longer has a legacy connection older code could send through.
    app.assert_database_missing("social_connections", json!({"user_id":team.owner.id}))
        .await;

    assert_eq!(
        switch(&app, &team.member, team.workspace, account, false).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        save_schedule(&app, &team.member, team.workspace, daily_slots(Some(account))).await,
        StatusCode::FORBIDDEN
    );
    app.post(format!("{}/delete", account_path(team.workspace, account)))
        .acting_as(&team.member)
        .json(json!({}))
        .await
        .assert_forbidden();
    // A private account has no switch.
    assert_eq!(
        switch(&app, &team.member, team.workspace, members_account, true).await,
        StatusCode::FORBIDDEN
    );

    // The connector hands ownership over and may still remove their own credential.
    app.post(format!("/workspaces/{}/actions", team.workspace))
        .acting_as(&team.owner)
        .json(json!({"action":"transfer","member_id":team.member.id}))
        .await
        .assert_ok();
    app.assert_database_has(
        "workspace_memberships",
        json!({"workspace_id":team.workspace,"user_id":team.owner.id,"role":"member"}),
    )
    .await;
    app.post(format!("{}/delete", account_path(team.workspace, account)))
        .acting_as(&team.owner)
        .json(json!({}))
        .await
        .assert_ok();
    app.assert_database_missing("social_accounts", json!({"id":account}))
        .await;
    Ok(())
}

#[laravel::test]
async fn a_shared_account_keeps_its_schedule_and_its_queue_whoever_writes(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Shared queue").await?;
    assert_eq!(
        save_schedule(&app, &team.owner, team.workspace, daily_slots(None)).await,
        StatusCode::FOUND
    );
    let account = shared_account(&app, &team, true).await?;
    // The owner's posting times moved to the shared account.
    app.assert_database_missing("social_posting_schedules", json!({"user_id":team.owner.id}))
        .await;
    app.assert_database_has("social_account_schedules", json!({"account_id":account,"enabled":true}))
        .await;

    let (first, _) = draft(&app, &team.owner, team.workspace, "first").await?;
    let (second, _) = draft(&app, &team.member, team.workspace, "second").await?;
    assert_eq!(
        send(&app, &team.owner, team.workspace, first, "queue", Some(account)).await?,
        StatusCode::OK
    );
    assert_eq!(
        send(&app, &team.member, team.workspace, second, "queue", Some(account)).await?,
        StatusCode::OK
    );
    assert_ne!(
        due_at(first).await?,
        due_at(second).await?,
        "two authors never take the same slot of one account"
    );

    // A member's private account has its own queue, which the shared one does not fill.
    assert_eq!(
        save_schedule(&app, &team.member, team.workspace, daily_slots(None)).await,
        StatusCode::FOUND
    );
    let (own, _) = draft(&app, &team.member, team.workspace, "own").await?;
    assert_eq!(
        send(&app, &team.member, team.workspace, own, "queue", None).await?,
        StatusCode::OK
    );
    assert_eq!(
        due_at(own).await?,
        due_at(first).await?,
        "the first slot of another queue"
    );
    Ok(())
}

#[laravel::test]
async fn the_page_lists_what_the_reader_may_see_and_never_a_credential(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Listed").await?;
    let account = shared_account(&app, &team, false).await?;
    let page = app
        .get(format!("/w/{}/publishing", team.workspace))
        .acting_as(&team.member)
        .await;
    let inertia = page.assert_inertia();
    let accounts = inertia
        .prop("accounts")
        .expect("accounts")
        .as_array()
        .expect("list")
        .clone();
    assert_eq!(
        accounts.len(),
        2,
        "the shared account and the member's own: {accounts:?}"
    );
    let shared = accounts
        .iter()
        .find(|entry| entry["id"] == json!(account))
        .expect("shared");
    assert_eq!(shared["canPublish"], false);
    assert_eq!(shared["canManage"], false);
    assert_eq!(shared["canShare"], false, "already shared");
    let own = accounts
        .iter()
        .find(|entry| entry["id"] != json!(account))
        .expect("own");
    assert_eq!(own["mine"], true);
    assert_eq!(own["canPublish"], true);
    assert_eq!(own["canShare"], true, "its connector may ask");
    assert_eq!(inertia.prop("accountShares"), Some(&json!([])));
    let text = serde_json::to_string(&accounts).expect("json");
    assert!(!text.contains("credential"), "{text}");
    let stored = db::table("social_accounts")
        .value::<String>("credential")
        .await?
        .expect("credential");
    assert!(!text.contains(&stored), "{text}");
    Ok(())
}

#[laravel::test]
async fn another_workspace_never_reaches_an_account(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Isolated").await?;
    let account = shared_account(&app, &team, true).await?;
    let outsiders = account_of(&team.outsider, team.elsewhere).await?;

    assert_eq!(
        switch(&app, &team.outsider, team.workspace, account, false).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        share(&app, &team.outsider, team.workspace, outsiders).await,
        StatusCode::NOT_FOUND
    );
    // Their own workspace does not hold the account either.
    assert_eq!(
        switch(&app, &team.outsider, team.elsewhere, account, false).await,
        StatusCode::NOT_FOUND
    );
    app.post(format!("{}/delete", account_path(team.elsewhere, account)))
        .acting_as(&team.outsider)
        .json(json!({}))
        .await
        .assert_not_found();
    let (post, _) = draft(&app, &team.outsider, team.elsewhere, "outsider").await?;
    assert_eq!(
        send(&app, &team.outsider, team.elsewhere, post, "schedule", Some(account)).await?,
        StatusCode::NOT_FOUND
    );

    // A publication cannot even be tampered to point at another workspace's account: the
    // database refuses it, so no worker can ever send through it.
    assert_eq!(
        send(&app, &team.outsider, team.elsewhere, post, "schedule", None).await?,
        StatusCode::OK
    );
    let tampered = db::table("publications")
        .filter(col("post_id").eq(post))
        .update(values! { account_id: account })
        .await;
    assert!(tampered.is_err(), "another workspace's account is refused");
    app.assert_database_missing("publications", json!({"post_id":post,"account_id":account}))
        .await;

    // The worker does not rely on that key: a row that names the account anyway, as data written
    // before the key existed could, still fails closed without a provider call.
    db::transaction(async move |tx| {
        tx.query("SET LOCAL session_replication_role = replica")
            .statement()
            .await?;
        tx.query("UPDATE publications SET account_id=$2 WHERE post_id=$1")
            .bind(post)
            .bind(account)
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    app.travel(2.minutes());
    worker::process(post).await?;
    app.assert_database_has("publications", json!({"post_id":post,"state":"failed"}))
        .await;
    app.assert_database_missing("publications", json!({"post_id":post,"state":"published"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn removing_a_member_stops_what_they_scheduled_through_a_shared_account(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Leaving").await?;
    let account = shared_account(&app, &team, true).await?;
    let (post, _) = draft(&app, &team.owner, team.workspace, "owners-draft").await?;
    assert_eq!(
        send(&app, &team.member, team.workspace, post, "schedule", Some(account)).await?,
        StatusCode::OK
    );
    app.post(format!("/workspaces/{}/actions", team.workspace))
        .acting_as(&team.owner)
        .json(json!({"action":"remove","member_id":team.member.id}))
        .await
        .assert_ok();
    app.assert_database_has(
        "publications",
        json!({"post_id":post,"state":"cancelled","error":"author_left"}),
    )
    .await;
    app.travel(2.minutes());
    worker::process(post).await?;
    app.assert_database_count("publication_attempts", 0).await;
    Ok(())
}

#[laravel::test]
async fn turning_the_switch_off_stops_a_members_post_before_the_provider(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Switched off").await?;
    let account = shared_account(&app, &team, true).await?;
    let (post, _) = draft(&app, &team.member, team.workspace, "members-draft").await?;
    assert_eq!(
        send(&app, &team.member, team.workspace, post, "schedule", Some(account)).await?,
        StatusCode::OK
    );
    assert_eq!(
        switch(&app, &team.owner, team.workspace, account, false).await,
        StatusCode::OK
    );
    app.travel(2.minutes());
    worker::process(post).await?;
    app.assert_database_count("publication_attempts", 0).await;
    app.assert_database_has(
        "publications",
        json!({"post_id":post,"state":"failed","error":"access_revoked","attempts":0}),
    )
    .await;
    // A second dispatch finds nothing left to send.
    worker::process(post).await?;
    app.assert_database_count("publication_attempts", 0).await;
    Ok(())
}

#[laravel::test]
async fn a_member_cancels_their_post_only_while_they_may_publish_through_its_account(
    app: Application,
) -> laravel::Result<()> {
    let team = team(&app, "Cancelling").await?;
    let account = shared_account(&app, &team, true).await?;
    let (post, _) = draft(&app, &team.member, team.workspace, "to-cancel").await?;
    assert_eq!(
        send(&app, &team.member, team.workspace, post, "schedule", Some(account)).await?,
        StatusCode::OK
    );
    assert_eq!(
        switch(&app, &team.owner, team.workspace, account, false).await,
        StatusCode::OK
    );
    let revision = revision(post).await?;
    app.post(format!("/w/{}/publishing/posts", team.workspace))
        .acting_as(&team.member)
        .json(json!({"action":"cancel","id":post,"revision":revision}))
        .await
        .assert_forbidden();
    app.post(format!("/w/{}/publishing/posts", team.workspace))
        .acting_as(&team.owner)
        .json(json!({"action":"cancel","id":post,"revision":revision}))
        .await
        .assert_ok();
    app.assert_database_has("publications", json!({"post_id":post,"state":"cancelled"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn racing_claims_during_a_disconnect_send_at_most_once(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Racing").await?;
    let account = shared_account(&app, &team, true).await?;
    let (post, _) = draft(&app, &team.member, team.workspace, "raced").await?;
    assert_eq!(
        send(&app, &team.member, team.workspace, post, "schedule", Some(account)).await?,
        StatusCode::OK
    );
    app.travel(2.minutes());
    let disconnect = async {
        app.post(format!("{}/delete", account_path(team.workspace, account)))
            .acting_as(&team.owner)
            .json(json!({}))
            .await
            .assert_ok();
    };
    let (first, second, ()) = tokio::join!(worker::process(post), worker::process(post), disconnect);
    first?;
    second?;
    let attempts = db::table("publication_attempts")
        .filter(col("post_id").eq(post))
        .count()
        .await?;
    let state = db::table("publications")
        .filter(col("post_id").eq(post))
        .value::<String>("state")
        .await?
        .expect("state");
    assert!(attempts <= 1, "{attempts} attempts");
    // Either the claim won and the post went out once, or the disconnect won and nothing did.
    match state.as_str() {
        "published" => assert_eq!(attempts, 1),
        "cancelled" => assert_eq!(attempts, 0),
        other => panic!("unexpected state {other}"),
    }
    // Nothing is left to claim.
    worker::process(post).await?;
    let after = db::table("publication_attempts")
        .filter(col("post_id").eq(post))
        .count()
        .await?;
    assert_eq!(after, attempts);
    Ok(())
}

/// From the CodeRabbit review of step 5b: whoever scheduled a post may take it back off the
/// account, even when someone else wrote it.
#[laravel::test]
async fn whoever_scheduled_a_post_may_cancel_it(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Scheduler cancels").await?;
    let account = shared_account(&app, &team, true).await?;
    let (post, _) = draft(&app, &team.owner, team.workspace, "owners-draft").await?;
    assert_eq!(
        send(&app, &team.member, team.workspace, post, "schedule", Some(account)).await?,
        StatusCode::OK
    );
    let page = app
        .get(format!("/w/{}/publishing", team.workspace))
        .acting_as(&team.member)
        .await;
    let inertia = page.assert_inertia();
    let entry = inertia
        .prop("posts")
        .expect("posts")
        .as_array()
        .expect("list")
        .iter()
        .find(|entry| entry["id"] == json!(post))
        .expect("post")
        .clone();
    assert_eq!(entry["can_cancel"], true);
    app.post(format!("/w/{}/publishing/posts", team.workspace))
        .acting_as(&team.member)
        .json(json!({"action":"cancel","id":post,"revision":revision(post).await?}))
        .await
        .assert_ok();
    app.assert_database_has("publications", json!({"post_id":post,"state":"cancelled"}))
        .await;
    Ok(())
}

/// From the CodeRabbit review of step 5b: disconnecting with no account of one's own cancels
/// nothing, and never someone else's waiting posts.
#[laravel::test]
async fn disconnecting_without_an_account_cancels_nothing_elsewhere(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Nothing to disconnect").await?;
    let (post, _) = draft(&app, &team.outsider, team.elsewhere, "outsiders-post").await?;
    assert_eq!(
        send(&app, &team.outsider, team.elsewhere, post, "schedule", None).await?,
        StatusCode::OK
    );
    // A post queued by code from before accounts carries no account.
    db::table("publications")
        .filter(col("post_id").eq(post))
        .update(values! { account_id: None::<uuid::Uuid> })
        .await?;
    for _ in 0..2 {
        app.post(format!("/w/{}/publishing/disconnect", team.workspace))
            .acting_as(&team.member)
            .json(json!({}))
            .await
            .assert_ok();
    }
    app.assert_database_has("publications", json!({"post_id":post,"state":"scheduled"}))
        .await;
    Ok(())
}

/// Unbinds a publication, as code from before accounts left it.
async fn unbind(post: uuid::Uuid) -> laravel::Result<()> {
    db::table("publications")
        .filter(col("post_id").eq(post))
        .update(values! { account_id: None::<uuid::Uuid> })
        .await
        .map(drop)
}

/// From the CodeRabbit review of step 5b: a post queued by older code follows the account when its
/// connector shares it, and holds its slot in the private queue until then.
#[laravel::test]
async fn a_legacy_queued_post_holds_its_slot_and_follows_a_shared_account(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Legacy queue").await?;
    assert_eq!(
        save_schedule(&app, &team.owner, team.workspace, daily_slots(None)).await,
        StatusCode::FOUND
    );
    let (legacy, _) = draft(&app, &team.owner, team.workspace, "legacy").await?;
    assert_eq!(
        send(&app, &team.owner, team.workspace, legacy, "queue", None).await?,
        StatusCode::OK
    );
    unbind(legacy).await?;
    let (next, _) = draft(&app, &team.owner, team.workspace, "next").await?;
    assert_eq!(
        send(&app, &team.owner, team.workspace, next, "queue", None).await?,
        StatusCode::OK
    );
    assert_ne!(
        due_at(legacy).await?,
        due_at(next).await?,
        "the legacy post keeps its slot"
    );

    let account = shared_account(&app, &team, false).await?;
    app.assert_database_has("publications", json!({"post_id":legacy,"account_id":account}))
        .await;
    // Due now, while the demo credential is still valid.
    db::table("publications")
        .filter(col("post_id").eq(legacy))
        .update(values! { due_at: laravel::now().timestamp().as_second() - 1 })
        .await?;
    worker::process(legacy).await?;
    app.assert_database_has("publications", json!({"post_id":legacy,"state":"published"}))
        .await;
    Ok(())
}

/// From the CodeRabbit review of step 5b: once a member's account is shared, their schedule for
/// that network is the shared account's, so a save that does not name it is refused.
#[laravel::test]
async fn a_schedule_saved_without_its_shared_account_is_refused(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Orphan schedule").await?;
    let account = shared_account(&app, &team, false).await?;
    assert_eq!(
        save_schedule(&app, &team.owner, team.workspace, daily_slots(None)).await,
        StatusCode::CONFLICT
    );
    app.assert_database_missing("social_posting_schedules", json!({"user_id":team.owner.id}))
        .await;
    assert_eq!(
        save_schedule(&app, &team.owner, team.workspace, daily_slots(Some(account))).await,
        StatusCode::FOUND
    );
    Ok(())
}

fn share_requests_path(workspace: uuid::Uuid) -> String {
    format!("/w/{workspace}/publishing/account-shares")
}

/// Asks to share `account` as `user` and returns the answer's status and request id.
async fn ask(
    app: &Application,
    user: &User,
    workspace: uuid::Uuid,
    account: uuid::Uuid,
) -> (StatusCode, serde_json::Value) {
    let response = app
        .post(format!("{}/shares", account_path(workspace, account)))
        .acting_as(user)
        .json(json!({}))
        .await;
    let status = response.status();
    let body = if status == StatusCode::OK {
        response.json()
    } else {
        json!(null)
    };
    (status, body)
}

async fn decide(
    app: &Application,
    user: &User,
    workspace: uuid::Uuid,
    request: &serde_json::Value,
    approve: bool,
) -> StatusCode {
    let id = request.as_str().expect("request id");
    app.post(format!("{}/{id}", share_requests_path(workspace)))
        .acting_as(user)
        .json(json!({"approve":approve}))
        .await
        .status()
}

async fn withdraw(app: &Application, user: &User, workspace: uuid::Uuid, request: &serde_json::Value) -> StatusCode {
    let id = request.as_str().expect("request id");
    app.post(format!("{}/{id}/delete", share_requests_path(workspace)))
        .acting_as(user)
        .json(json!({}))
        .await
        .status()
}

async fn requests(app: &Application, user: &User, workspace: uuid::Uuid) -> serde_json::Value {
    let response = app.get(share_requests_path(workspace)).acting_as(user).await;
    response.assert_ok();
    response.json()
}

#[laravel::test]
async fn a_member_shares_their_account_only_once_an_owner_approves(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Asked").await?;
    let account = account_of(&team.member, team.workspace).await?;
    assert_eq!(
        save_schedule(&app, &team.member, team.workspace, daily_slots(None)).await,
        StatusCode::FOUND
    );
    let (status, asked) = ask(&app, &team.member, team.workspace, account).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(asked["status"], "pending");
    let request = asked["id"].clone();
    // Asking again while it waits returns the same request.
    assert_eq!(ask(&app, &team.member, team.workspace, account).await.1["id"], request);
    app.assert_database_count("social_account_share_requests", 1).await;
    app.assert_database_has("social_accounts", json!({"id":account,"visibility":"private"}))
        .await;

    // The member cannot approve their own request; the owner sees it and may.
    assert_eq!(
        decide(&app, &team.member, team.workspace, &request, true).await,
        StatusCode::FORBIDDEN
    );
    let mine = requests(&app, &team.member, team.workspace).await;
    assert_eq!(mine[0]["mine"], true);
    assert_eq!(mine[0]["canDecide"], false);
    assert_eq!(mine[0]["canWithdraw"], true);
    let owners = requests(&app, &team.owner, team.workspace).await;
    assert_eq!(owners[0]["canDecide"], true);
    // The Publishing page carries the same list as its `accountShares` prop on Preferences,
    // and returns an empty default on other views.
    let default_page = app
        .get(format!("/w/{}/publishing", team.workspace))
        .acting_as(&team.owner)
        .await;
    assert_eq!(default_page.assert_inertia().prop("accountShares"), Some(&json!([])));
    let page = app
        .get(format!("/w/{}/publishing?view=preferences", team.workspace))
        .acting_as(&team.owner)
        .await;
    assert_eq!(page.assert_inertia().prop("accountShares"), Some(&owners));
    assert_eq!(owners[0]["canWithdraw"], false);
    assert_eq!(owners[0]["provider"], "linkedin");
    let text = serde_json::to_string(&owners).expect("json");
    let stored = db::table("social_accounts")
        .filter(col("id").eq(account))
        .value::<String>("credential")
        .await?
        .expect("credential");
    assert!(!text.contains(&stored) && !text.contains("credential"), "{text}");

    assert_eq!(
        decide(&app, &team.owner, team.workspace, &request, true).await,
        StatusCode::OK
    );
    // Shared as any new shared account: members may not publish through it until an owner allows.
    app.assert_database_has(
        "social_accounts",
        json!({"id":account,"visibility":"workspace","members_can_publish":false,
            "connected_by":team.member.id,"updated_by":team.owner.id}),
    )
    .await;
    app.assert_database_has(
        "social_account_share_requests",
        json!({"id":request,"status":"approved","requested_by":team.member.id,"decided_by":team.owner.id}),
    )
    .await;
    app.assert_database_has("social_account_schedules", json!({"account_id":account}))
        .await;
    app.assert_database_missing("social_posting_schedules", json!({"user_id":team.member.id}))
        .await;
    assert_eq!(
        decide(&app, &team.owner, team.workspace, &request, true).await,
        StatusCode::CONFLICT,
        "decided once"
    );
    let (post, _) = draft(&app, &team.owner, team.workspace, "through-members").await?;
    assert_eq!(
        send(&app, &team.member, team.workspace, post, "schedule", Some(account)).await?,
        StatusCode::FORBIDDEN
    );
    // The connector may still remove their own credential.
    app.post(format!("{}/delete", account_path(team.workspace, account)))
        .acting_as(&team.member)
        .json(json!({}))
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn a_rejected_or_withdrawn_request_shares_nothing(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Declined").await?;
    let account = account_of(&team.member, team.workspace).await?;
    let first = ask(&app, &team.member, team.workspace, account).await.1["id"].clone();
    assert_eq!(
        decide(&app, &team.owner, team.workspace, &first, false).await,
        StatusCode::OK
    );
    app.assert_database_has("social_account_share_requests", json!({"id":first,"status":"rejected"}))
        .await;
    assert_eq!(
        withdraw(&app, &team.member, team.workspace, &first).await,
        StatusCode::CONFLICT
    );

    let second = ask(&app, &team.member, team.workspace, account).await.1["id"].clone();
    assert_ne!(first, second, "a new request after a rejection");
    // Only the requester withdraws; an owner decides instead.
    assert_eq!(
        withdraw(&app, &team.owner, team.workspace, &second).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        withdraw(&app, &team.member, team.workspace, &second).await,
        StatusCode::OK
    );
    assert_eq!(
        decide(&app, &team.owner, team.workspace, &second, true).await,
        StatusCode::CONFLICT
    );
    app.assert_database_has("social_accounts", json!({"id":account,"visibility":"private"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn only_the_connector_asks_and_other_workspaces_never_see_a_request(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Consent").await?;
    let members = account_of(&team.member, team.workspace).await?;
    // Nobody else consents for the connector, owners included.
    assert_eq!(
        ask(&app, &team.owner, team.workspace, members).await.0,
        StatusCode::NOT_FOUND
    );
    let request = ask(&app, &team.member, team.workspace, members).await.1["id"].clone();
    assert_eq!(
        decide(&app, &team.outsider, team.workspace, &request, true).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        decide(&app, &team.outsider, team.elsewhere, &request, true).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(requests(&app, &team.outsider, team.elsewhere).await, json!([]));
    app.get(share_requests_path(team.workspace))
        .acting_as(&team.outsider)
        .await
        .assert_not_found();
    // A second member sees neither the request nor the account.
    let other = User::factory().create().await?;
    db::table("workspace_memberships")
        .insert(values! { workspace_id: team.workspace, user_id: other.id, role: "member" })
        .await?;
    assert_eq!(requests(&app, &other, team.workspace).await, json!([]));
    assert_eq!(
        withdraw(&app, &other, team.workspace, &request).await,
        StatusCode::NOT_FOUND
    );
    Ok(())
}

#[laravel::test]
async fn a_disconnect_or_a_removal_cancels_a_waiting_request(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Gone").await?;
    let account = account_of(&team.member, team.workspace).await?;
    let request = ask(&app, &team.member, team.workspace, account).await.1["id"].clone();
    app.post(format!("{}/delete", account_path(team.workspace, account)))
        .acting_as(&team.member)
        .json(json!({}))
        .await
        .assert_ok();
    app.assert_database_has(
        "social_account_share_requests",
        json!({"id":request,"status":"cancelled","account_id":null}),
    )
    .await;
    assert_eq!(
        decide(&app, &team.owner, team.workspace, &request, true).await,
        StatusCode::CONFLICT
    );

    app.post(format!("/w/{}/publishing/connect", team.workspace))
        .acting_as(&team.member)
        .json(json!({}))
        .await
        .assert_ok();
    let again = account_of(&team.member, team.workspace).await?;
    let waiting = ask(&app, &team.member, team.workspace, again).await.1["id"].clone();
    app.post(format!("/workspaces/{}/actions", team.workspace))
        .acting_as(&team.owner)
        .json(json!({"action":"remove","member_id":team.member.id}))
        .await
        .assert_ok();
    app.assert_database_has(
        "social_account_share_requests",
        json!({"id":waiting,"status":"cancelled"}),
    )
    .await;
    app.assert_database_count("social_accounts", 2).await;
    Ok(())
}

#[laravel::test]
async fn approval_refuses_an_identity_the_workspace_already_shares(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Same identity").await?;
    let owners = shared_account(&app, &team, false).await?;
    let subject = db::table("social_accounts")
        .filter(col("id").eq(owners))
        .value::<String>("provider_account_id")
        .await?
        .expect("subject");
    let members = account_of(&team.member, team.workspace).await?;
    db::table("social_accounts")
        .filter(col("id").eq(members))
        .update(values! { provider_account_id: subject })
        .await?;
    let request = ask(&app, &team.member, team.workspace, members).await.1["id"].clone();
    assert_eq!(
        decide(&app, &team.owner, team.workspace, &request, true).await,
        StatusCode::CONFLICT
    );
    app.assert_database_has(
        "social_account_share_requests",
        json!({"id":request,"status":"pending"}),
    )
    .await;
    app.assert_database_has("social_accounts", json!({"id":members,"visibility":"private"}))
        .await;
    Ok(())
}

/// From the CodeRabbit review of #91: a member who asked and then became an owner shares at once,
/// which answers their waiting request instead of leaving it open for an approval that would fail.
#[laravel::test]
async fn sharing_as_a_new_owner_answers_the_request_made_as_a_member(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Promoted").await?;
    let account = account_of(&team.member, team.workspace).await?;
    let request = ask(&app, &team.member, team.workspace, account).await.1["id"].clone();
    app.post(format!("/workspaces/{}/actions", team.workspace))
        .acting_as(&team.owner)
        .json(json!({"action":"transfer","member_id":team.member.id}))
        .await
        .assert_ok();
    let (status, shared) = ask(&app, &team.member, team.workspace, account).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(shared, json!({"id":null,"status":"shared"}));
    app.assert_database_has(
        "social_account_share_requests",
        json!({"id":request,"status":"approved","decided_by":team.member.id}),
    )
    .await;
    app.assert_database_has(
        "social_accounts",
        json!({"id":account,"visibility":"workspace","updated_by":team.member.id}),
    )
    .await;
    let listed = requests(&app, &team.member, team.workspace).await;
    assert_eq!(listed[0]["canDecide"], false, "{listed}");
    Ok(())
}

/// Turning the switch off while two workers race for a member's post: the post goes out at most
/// once, before the change, or not at all; the switch never lets a later claim through.
#[laravel::test]
async fn racing_claims_while_an_owner_turns_the_switch_off_send_at_most_once(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Racing switch").await?;
    let account = shared_account(&app, &team, true).await?;
    let (post, _) = draft(&app, &team.member, team.workspace, "raced-switch").await?;
    assert_eq!(
        send(&app, &team.member, team.workspace, post, "schedule", Some(account)).await?,
        StatusCode::OK
    );
    app.travel(2.minutes());
    let off = async {
        assert_eq!(
            switch(&app, &team.owner, team.workspace, account, false).await,
            StatusCode::OK
        );
    };
    let (first, second, ()) = tokio::join!(worker::process(post), worker::process(post), off);
    first?;
    second?;
    let attempts = db::table("publication_attempts")
        .filter(col("post_id").eq(post))
        .count()
        .await?;
    let row = db::table("publications").filter(col("post_id").eq(post));
    let state = row.clone().value::<String>("state").await?.expect("state");
    assert!(attempts <= 1, "{attempts} attempts");
    match state.as_str() {
        "published" => assert_eq!(attempts, 1),
        "failed" => {
            assert_eq!(attempts, 0);
            assert_eq!(row.value::<String>("error").await?.as_deref(), Some("access_revoked"));
        }
        other => panic!("unexpected state {other}"),
    }
    app.assert_database_has("social_accounts", json!({"id":account,"members_can_publish":false}))
        .await;
    worker::process(post).await?;
    let after = db::table("publication_attempts")
        .filter(col("post_id").eq(post))
        .count()
        .await?;
    assert_eq!(after, attempts, "nothing is left to claim");
    Ok(())
}

async fn unshare(app: &Application, user: &User, workspace: uuid::Uuid, account: uuid::Uuid) -> StatusCode {
    app.post(format!("{}/shares/delete", account_path(workspace, account)))
        .acting_as(user)
        .json(json!({}))
        .await
        .status()
}

async fn state(post: uuid::Uuid) -> laravel::Result<String> {
    Ok(db::table("publications")
        .filter(col("post_id").eq(post))
        .value::<String>("state")
        .await?
        .expect("state"))
}

/// The LinkedIn channel as `user` reads it on the Publishing page.
async fn linkedin_channel(app: &Application, user: &User, workspace: uuid::Uuid) -> serde_json::Value {
    let page = app.get(format!("/w/{workspace}/publishing")).acting_as(user).await;
    page.assert_inertia().prop("channels").expect("channels")["linkedin"].clone()
}

#[laravel::test]
async fn stopping_sharing_returns_the_account_to_its_connector_and_cancels_what_others_scheduled(
    app: Application,
) -> laravel::Result<()> {
    let team = team(&app, "Unshare").await?;
    assert_eq!(
        save_schedule(&app, &team.owner, team.workspace, daily_slots(None)).await,
        StatusCode::FOUND
    );
    let account = shared_account(&app, &team, true).await?;
    let (owners, _) = draft(&app, &team.owner, team.workspace, "owners").await?;
    let (members, _) = draft(&app, &team.member, team.workspace, "members").await?;
    // A teammate's post the connector scheduled could not go out through a personal profile either.
    let (handed, _) = draft(&app, &team.member, team.workspace, "handed").await?;
    for (user, post) in [(&team.owner, owners), (&team.member, members), (&team.owner, handed)] {
        assert_eq!(
            send(&app, user, team.workspace, post, "schedule", Some(account)).await?,
            StatusCode::OK
        );
    }

    assert_eq!(
        unshare(&app, &team.member, team.workspace, account).await,
        StatusCode::FORBIDDEN,
        "a member who did not connect it"
    );
    assert_eq!(
        unshare(&app, &team.outsider, team.elsewhere, account).await,
        StatusCode::NOT_FOUND,
        "another workspace"
    );
    assert_eq!(
        unshare(&app, &team.owner, team.workspace, account).await,
        StatusCode::OK
    );

    app.assert_database_has(
        "social_accounts",
        json!({"id":account,"visibility":"private","connected_by":team.owner.id,"members_can_publish":false}),
    )
    .await;
    assert_eq!(
        state(owners).await?,
        "scheduled",
        "the connector's own post keeps its place"
    );
    assert_eq!(state(members).await?, "cancelled");
    assert_eq!(state(handed).await?, "cancelled");
    // The posting times went back with it.
    app.assert_database_missing("social_account_schedules", json!({"account_id":account}))
        .await;
    app.assert_database_has(
        "social_posting_schedules",
        json!({"workspace_id":team.workspace,"user_id":team.owner.id,"network":"linkedin","enabled":true}),
    )
    .await;
    app.assert_database_count("social_posting_schedule_slots", 14).await;
    // A private account has nothing to stop sharing.
    assert_eq!(
        unshare(&app, &team.owner, team.workspace, account).await,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    // Shared again, it carries the schedule along once more.
    assert_eq!(share(&app, &team.owner, team.workspace, account).await, StatusCode::OK);
    app.assert_database_has("social_account_schedules", json!({"account_id":account,"enabled":true}))
        .await;
    Ok(())
}

#[laravel::test]
async fn an_owner_stops_sharing_a_members_account_and_it_stays_the_members(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Owner unshares").await?;
    let account = account_of(&team.member, team.workspace).await?;
    let (_, asked) = ask(&app, &team.member, team.workspace, account).await;
    assert_eq!(
        decide(&app, &team.owner, team.workspace, &asked["id"], true).await,
        StatusCode::OK
    );

    assert_eq!(
        unshare(&app, &team.owner, team.workspace, account).await,
        StatusCode::OK
    );
    app.assert_database_has(
        "social_accounts",
        json!({"id":account,"visibility":"private","connected_by":team.member.id}),
    )
    .await;
    // It is the member's personal profile again: the owner no longer reaches it.
    let (owners, _) = draft(&app, &team.owner, team.workspace, "owners").await?;
    assert_eq!(
        send(&app, &team.owner, team.workspace, owners, "schedule", Some(account)).await?,
        StatusCode::NOT_FOUND
    );
    let (members, _) = draft(&app, &team.member, team.workspace, "members").await?;
    assert_eq!(
        send(&app, &team.member, team.workspace, members, "schedule", None).await?,
        StatusCode::OK
    );
    app.assert_database_has("publications", json!({"post_id":members,"account_id":account}))
        .await;

    // Its connector, a member, may stop sharing it too once an owner shared it again.
    let (_, asked) = ask(&app, &team.member, team.workspace, account).await;
    assert_eq!(
        decide(&app, &team.owner, team.workspace, &asked["id"], true).await,
        StatusCode::OK
    );
    assert_eq!(
        unshare(&app, &team.member, team.workspace, account).await,
        StatusCode::OK
    );
    app.assert_database_has("social_accounts", json!({"id":account,"visibility":"private"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn stopping_sharing_waits_while_the_connector_has_another_private_account(
    app: Application,
) -> laravel::Result<()> {
    let team = team(&app, "Second profile").await?;
    let account = shared_account(&app, &team, false).await?;
    app.post(format!("/w/{}/publishing/connect", team.workspace))
        .acting_as(&team.owner)
        .json(json!({}))
        .await
        .assert_ok();

    assert_eq!(
        unshare(&app, &team.owner, team.workspace, account).await,
        StatusCode::CONFLICT
    );
    app.assert_database_has("social_accounts", json!({"id":account,"visibility":"workspace"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn sharing_keeps_the_channel_connected_through_the_shared_account(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Channel").await?;
    let account = shared_account(&app, &team, false).await?;

    let owners = linkedin_channel(&app, &team.owner, team.workspace).await;
    assert_eq!(owners["connected"], true, "{owners}");
    assert_eq!(owners["account"], json!(account));
    assert_eq!(owners["scheduleEditable"], true);
    // A post that names no account goes out through the shared one.
    let (post, _) = draft(&app, &team.owner, team.workspace, "default").await?;
    assert_eq!(
        send(&app, &team.owner, team.workspace, post, "schedule", None).await?,
        StatusCode::OK
    );
    app.assert_database_has("publications", json!({"post_id":post,"account_id":account}))
        .await;

    // A member keeps their own profile first; without it, the shared one once the switch allows it.
    let own = account_of(&team.member, team.workspace).await?;
    assert_eq!(
        linkedin_channel(&app, &team.member, team.workspace).await["account"],
        json!(own)
    );
    app.post(format!("/w/{}/publishing/disconnect", team.workspace))
        .acting_as(&team.member)
        .json(json!({}))
        .await
        .assert_ok();
    let members = linkedin_channel(&app, &team.member, team.workspace).await;
    assert_eq!(members["connected"], false, "{members}");
    assert_eq!(members["account"], json!(null));
    assert_eq!(
        switch(&app, &team.owner, team.workspace, account, true).await,
        StatusCode::OK
    );
    let members = linkedin_channel(&app, &team.member, team.workspace).await;
    assert_eq!(members["connected"], true, "{members}");
    assert_eq!(members["account"], json!(account));
    assert_eq!(members["scheduleEditable"], false, "a shared schedule is an owner's");
    Ok(())
}

#[laravel::test]
async fn racing_claims_while_sharing_stops_send_a_members_post_at_most_once(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Racing unshare").await?;
    let account = shared_account(&app, &team, true).await?;
    let (post, _) = draft(&app, &team.member, team.workspace, "raced-unshare").await?;
    assert_eq!(
        send(&app, &team.member, team.workspace, post, "schedule", Some(account)).await?,
        StatusCode::OK
    );
    app.travel(2.minutes());
    let stop = async {
        assert_eq!(
            unshare(&app, &team.owner, team.workspace, account).await,
            StatusCode::OK
        );
    };
    let (first, second, ()) = tokio::join!(worker::process(post), worker::process(post), stop);
    first?;
    second?;
    let attempts = db::table("publication_attempts")
        .filter(col("post_id").eq(post))
        .count()
        .await?;
    assert!(attempts <= 1, "{attempts} attempts");
    // Either a claim came first and the post went out once, or the account became private first
    // and the member's post never reached it.
    match state(post).await?.as_str() {
        "published" => assert_eq!(attempts, 1),
        "cancelled" | "failed" => assert_eq!(attempts, 0),
        other => panic!("unexpected state {other}"),
    }
    worker::process(post).await?;
    let after = db::table("publication_attempts")
        .filter(col("post_id").eq(post))
        .count()
        .await?;
    assert_eq!(after, attempts, "nothing is left to claim");
    Ok(())
}
