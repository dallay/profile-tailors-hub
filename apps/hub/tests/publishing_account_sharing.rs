//! Step 5b of `docs/architecture/social-ownership-and-accounts.md`: a post goes out through an
//! account. A private account carries only what its connector wrote; a shared account is an
//! owner's, and a member's once an owner turns `members_can_publish` on. Whoever scheduled a post
//! must still be allowed to send it when the worker claims it, and a refusal never reaches the
//! provider.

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
    // Members ask before sharing (a later step); until then they may not share.
    assert_eq!(
        share(&app, &team.member, team.workspace, members_account).await,
        StatusCode::FORBIDDEN
    );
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
    let own = accounts
        .iter()
        .find(|entry| entry["id"] != json!(account))
        .expect("own");
    assert_eq!(own["mine"], true);
    assert_eq!(own["canPublish"], true);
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

    // A publication tampered to point at another workspace's account never goes out through it.
    assert_eq!(
        send(&app, &team.outsider, team.elsewhere, post, "schedule", None).await?,
        StatusCode::OK
    );
    db::table("publications")
        .filter(col("post_id").eq(post))
        .update(values! { account_id: account })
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
