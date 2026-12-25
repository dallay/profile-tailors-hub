//! Step 5a of `docs/architecture/social-ownership-and-accounts.md`: every connection is a private
//! channel account. For one release `social_connections` mirrors the private accounts both ways,
//! so code from before this step stays safe to run against the same database.

mod support;

#[path = "../database/migrations/2026_12_26_000000_social_accounts.rs"]
mod accounts_migration;

use app::{models::User, publishing::worker};
use laravel::{
    db::{self, col, values},
    testing::prelude::*,
};
use support::create_workspace;

struct Team {
    workspace: uuid::Uuid,
    owner: User,
    member: User,
}

async fn team(app: &Application, name: &str) -> laravel::Result<Team> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let workspace = create_workspace(app, &owner, name).await?;
    db::table("workspace_memberships")
        .insert(values! { workspace_id: workspace, user_id: member.id, role: "member" })
        .await?;
    Ok(Team {
        workspace,
        owner,
        member,
    })
}

async fn connect(app: &Application, user: &User, workspace: uuid::Uuid) {
    app.post(format!("/w/{workspace}/publishing/connect"))
        .acting_as(user)
        .json(json!({}))
        .await
        .assert_ok();
}

async fn disconnect(app: &Application, user: &User, workspace: uuid::Uuid) {
    app.post(format!("/w/{workspace}/publishing/disconnect"))
        .acting_as(user)
        .json(json!({}))
        .await
        .assert_ok();
}

/// A `count(*)` statement's answer, read inside `tx`.
async fn one(tx: &mut db::Transaction<'_>, sql: &'static str) -> laravel::Result<i64> {
    Ok(tx.query(sql).scalar::<i64>().await?.expect("a count"))
}

async fn count(sql: &'static str) -> laravel::Result<i64> {
    db::transaction(async move |tx| one(tx, sql).await).await
}

/// The private account and its legacy mirror differ in nothing a delivery reads.
const MIRRORED: &str = "SELECT count(*) FROM social_accounts a JOIN social_connections c
    ON c.workspace_id=a.workspace_id AND c.user_id=a.connected_by AND c.network=a.provider
    WHERE a.visibility='private' AND c.subject=a.provider_account_id AND c.credential=a.credential
      AND c.expires_at=a.expires_at AND c.driver=a.driver AND c.delivery_target=a.delivery_target";

/// Schedules a fresh draft by `user` a minute ahead and returns the post.
async fn scheduled(app: &Application, user: &User, workspace: uuid::Uuid, key: &str) -> laravel::Result<uuid::Uuid> {
    let posts = format!("/w/{workspace}/publishing/posts");
    app.post(&posts)
        .acting_as(user)
        .json(json!({"request_key":key,"action":"save","body":format!("Draft {key}")}))
        .await
        .assert_ok();
    let post = db::table("posts").filter(col("request_key").eq(key));
    let id = post.clone().value::<uuid::Uuid>("id").await?.expect("post");
    let revision = post.value::<i64>("revision").await?.expect("revision");
    app.post(&posts)
        .acting_as(user)
        .json(json!({
            "action":"schedule","id":id,"revision":revision,"body":"Scheduled",
            "due":laravel::now().timestamp().as_second() + 60,"zone":"UTC",
            "driver":"simulated","expected_delivery_target":"simulated"
        }))
        .await
        .assert_ok();
    Ok(id)
}

#[laravel::test]
async fn a_connection_is_a_private_account_mirrored_into_the_legacy_table(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Accounts").await?;
    connect(&app, &team.member, team.workspace).await;

    app.assert_database_has(
        "social_accounts",
        json!({
            "workspace_id":team.workspace,"connected_by":team.member.id,"provider":"linkedin",
            "visibility":"private","members_can_publish":false,"health":"connected",
            "driver":"simulated","delivery_target":"simulated",
            "provider_account_id":format!("demo-{}", team.member.id)
        }),
    )
    .await;
    assert_eq!(
        count("SELECT count(*) FROM social_accounts WHERE connected_at IS NOT NULL").await?,
        1
    );
    assert_eq!(count(MIRRORED).await?, 1);
    assert_eq!(count("SELECT count(*) FROM social_connections").await?, 1);

    // A reconnect replaces the credential in both tables and clears a stale health flag.
    db::table("social_accounts")
        .update(values! { health: "needs_reconnect" })
        .await?;
    let before = db::table("social_accounts").value::<String>("credential").await?;
    connect(&app, &team.member, team.workspace).await;
    let after = db::table("social_accounts").value::<String>("credential").await?;
    assert_ne!(before, after, "a reconnect stores the new credential");
    app.assert_database_has("social_accounts", json!({"health":"connected"}))
        .await;
    assert_eq!(count(MIRRORED).await?, 1);

    disconnect(&app, &team.member, team.workspace).await;
    app.assert_database_count("social_accounts", 0).await;
    app.assert_database_count("social_connections", 0).await;
    Ok(())
}

#[laravel::test]
async fn writes_made_the_old_way_reach_the_accounts(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Old writes").await?;
    connect(&app, &team.member, team.workspace).await;
    let credential = db::table("social_accounts")
        .value::<String>("credential")
        .await?
        .expect("credential");

    // Code from before step 5a connects the owner by writing only the legacy table.
    db::table("social_connections")
        .insert(values! {
            workspace_id: team.workspace, user_id: team.owner.id, network: "linkedin",
            driver: "simulated", subject: "old-code-subject", credential: credential.clone(),
            expires_at: laravel::now().timestamp().as_second() + 3600, delivery_target: "simulated",
            created_by: team.owner.id, updated_by: team.owner.id
        })
        .await?;
    app.assert_database_has(
        "social_accounts",
        json!({"connected_by":team.owner.id,"provider_account_id":"old-code-subject","visibility":"private"}),
    )
    .await;
    assert_eq!(count(MIRRORED).await?, 2);

    // An old-style reconnect with a new credential clears the health flag; a new identity follows.
    db::table("social_accounts")
        .filter(col("connected_by").eq(team.owner.id))
        .update(values! { health: "needs_reconnect" })
        .await?;
    db::table("social_connections")
        .filter(col("user_id").eq(team.owner.id))
        .update(values! { subject: "old-code-renamed", credential: "replaced-credential" })
        .await?;
    app.assert_database_has(
        "social_accounts",
        json!({"connected_by":team.owner.id,"provider_account_id":"old-code-renamed","health":"connected"}),
    )
    .await;
    assert_eq!(count(MIRRORED).await?, 2);

    // An old-style disconnect leaves no usable credential in the new table.
    db::table("social_connections")
        .filter(col("user_id").eq(team.owner.id))
        .delete()
        .await?;
    app.assert_database_missing("social_accounts", json!({"connected_by":team.owner.id}))
        .await;
    app.assert_database_has("social_accounts", json!({"connected_by":team.member.id}))
        .await;
    assert_eq!(count(MIRRORED).await?, 1);
    Ok(())
}

#[laravel::test]
async fn queueing_records_the_account_the_post_goes_out_through(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Queued accounts").await?;
    connect(&app, &team.member, team.workspace).await;
    let post = scheduled(&app, &team.member, team.workspace, "through-account").await?;
    let account = db::table("social_accounts")
        .value::<uuid::Uuid>("id")
        .await?
        .expect("account");
    app.assert_database_has(
        "publications",
        json!({"post_id":post,"account_id":account,"state":"scheduled"}),
    )
    .await;

    // A disconnect cancels what waited for the account and forgets the reference.
    disconnect(&app, &team.member, team.workspace).await;
    app.assert_database_has("publications", json!({"post_id":post,"state":"cancelled"}))
        .await;
    assert_eq!(
        count("SELECT count(*) FROM publications WHERE account_id IS NOT NULL").await?,
        0,
        "the reference to the removed account is gone"
    );
    Ok(())
}

#[laravel::test]
async fn the_migration_makes_every_legacy_connection_a_private_account(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Backfill").await?;
    connect(&app, &team.member, team.workspace).await;
    connect(&app, &team.owner, team.workspace).await;
    let matched = scheduled(&app, &team.member, team.workspace, "matched").await?;
    let stale = scheduled(&app, &team.owner, team.workspace, "stale").await?;
    let member = team.member.id;

    let outcome = db::transaction(async move |tx| {
        // Back to the state before step 5a, with legacy rows the backfill must carry over.
        for sql in [
            "DROP TRIGGER social_connections_mirror ON social_connections",
            // Step 5b builds on the accounts table.
            "DROP TABLE social_account_share_requests",
            "DROP FUNCTION social_account_share_cancelled() CASCADE",
            "DROP TABLE social_account_schedule_slots",
            "DROP TABLE social_account_schedules",
            "ALTER TABLE publications DROP COLUMN account_id",
            "DROP TABLE social_accounts",
            "DROP FUNCTION social_accounts_mirror()",
            "DROP FUNCTION social_connections_mirror()",
        ] {
            tx.query(sql).statement().await?;
        }
        // The owner's queued post names an identity the owner no longer holds.
        tx.query("UPDATE publications SET subject='replaced-identity' WHERE post_id=$1")
            .bind(stale)
            .statement()
            .await?;
        // Two members may hold private connections to the same provider identity.
        tx.query("UPDATE social_connections SET subject='shared-identity' WHERE user_id<>$1")
            .bind(member)
            .statement()
            .await?;
        tx.query("UPDATE social_connections SET subject='shared-identity' WHERE user_id=$1")
            .bind(member)
            .statement()
            .await?;
        tx.query("UPDATE publications SET subject='shared-identity' WHERE post_id=$1")
            .bind(matched)
            .statement()
            .await?;

        accounts_migration::migrate(tx).await?;

        assert_eq!(one(tx, "SELECT count(*) FROM social_accounts").await?, 2);
        assert_eq!(one(tx, MIRRORED).await?, 2);
        assert_eq!(
            one(
                tx,
                "SELECT count(*) FROM social_accounts WHERE visibility='private' AND NOT members_can_publish
                   AND health='connected' AND connected_at IS NULL AND provider='linkedin'"
            )
            .await?,
            2
        );
        let linked = tx
            .query(
                "SELECT a.connected_by FROM publications d JOIN social_accounts a ON a.id=d.account_id
                  WHERE d.post_id=$1",
            )
            .bind(matched)
            .scalar::<uuid::Uuid>()
            .await?;
        assert_eq!(linked, Some(member), "the post goes out through its author's account");
        let unmatched = tx
            .query("SELECT account_id IS NULL FROM publications WHERE post_id=$1")
            .bind(stale)
            .scalar::<bool>()
            .await?;
        assert_eq!(unmatched, Some(true), "a stale identity matches no account");
        Err::<(), _>(laravel::Error::msg("abandoned"))
    })
    .await;
    assert!(outcome.expect_err("abandoned").to_string().contains("abandoned"));
    Ok(())
}

#[laravel::test]
async fn archiving_a_workspace_removes_its_accounts_and_their_mirror(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Archived accounts").await?;
    connect(&app, &team.member, team.workspace).await;
    connect(&app, &team.owner, team.workspace).await;
    db::table("workspaces")
        .filter(col("id").eq(team.workspace))
        .update(values! { archived_at: laravel::now().timestamp().as_second() })
        .await?;
    app.assert_database_count("social_accounts", 0).await;
    app.assert_database_count("social_connections", 0).await;
    Ok(())
}

#[laravel::test]
async fn a_removed_member_takes_their_accounts_and_nothing_waits_to_go_out(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Removed member").await?;
    connect(&app, &team.member, team.workspace).await;
    connect(&app, &team.owner, team.workspace).await;
    let pending = scheduled(&app, &team.member, team.workspace, "pending").await?;

    app.post(format!("/workspaces/{}/actions", team.workspace))
        .acting_as(&team.owner)
        .json(json!({"action":"remove","member_id":team.member.id}))
        .await
        .assert_ok();

    app.assert_database_missing("social_accounts", json!({"connected_by":team.member.id}))
        .await;
    app.assert_database_missing("social_connections", json!({"user_id":team.member.id}))
        .await;
    app.assert_database_has("social_accounts", json!({"connected_by":team.owner.id}))
        .await;
    app.assert_database_has("publications", json!({"post_id":pending,"state":"cancelled"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn deleting_a_user_deletes_the_accounts_they_connected(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Deleted user").await?;
    connect(&app, &team.member, team.workspace).await;
    db::table("users").filter(col("id").eq(team.member.id)).delete().await?;
    app.assert_database_count("social_accounts", 0).await;
    app.assert_database_count("social_connections", 0).await;
    Ok(())
}

#[laravel::test]
async fn no_page_or_answer_carries_a_credential(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Secrets").await?;
    connect(&app, &team.member, team.workspace).await;
    let secret = "plaintext-token-that-must-never-leave";
    let encrypted = laravel::crypt::encrypt_string(secret)?;
    db::table("social_accounts")
        .update(values! { credential: encrypted.clone() })
        .await?;

    for user in [&team.member, &team.owner] {
        for path in ["publishing", "publishing/transfers"] {
            let page = app.get(format!("/w/{}/{path}", team.workspace)).acting_as(user).await;
            page.assert_ok();
            let text = page.text();
            assert!(!text.contains(secret), "{path} leaks the token");
            assert!(!text.contains(&encrypted), "{path} leaks the stored credential");
            assert!(!text.contains("\"credential\""), "{path} names a credential field");
        }
    }
    Ok(())
}

#[laravel::test]
async fn a_post_never_goes_out_through_an_identity_it_was_not_queued_for(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Changed identity").await?;
    connect(&app, &team.member, team.workspace).await;
    let post = scheduled(&app, &team.member, team.workspace, "changed-identity").await?;
    // The member's account now belongs to another provider identity, and the post is due.
    db::table("social_accounts")
        .update(values! { provider_account_id: "someone-else" })
        .await?;
    db::table("publications")
        .filter(col("post_id").eq(post))
        .update(values! { due_at: laravel::now().timestamp().as_second() - 1 })
        .await?;

    worker::process(post).await?;

    app.assert_database_has(
        "publications",
        json!({"post_id":post,"state":"failed","error":"reconnect"}),
    )
    .await;
    Ok(())
}
