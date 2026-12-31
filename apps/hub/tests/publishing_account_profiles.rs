//! Channel account profiles stay current without pages calling a provider: a scheduled refresh
//! reads a few accounts whose last read is more than a week old, and a picture that no longer
//! loads may ask for an earlier read at most once a day.

mod support;

use app::{models::User, publishing::profiles};
use laravel::{
    db::{self, col, values},
    http::StatusCode,
    testing::prelude::*,
};
use support::create_workspace;

const DAY: i64 = 24 * 60 * 60;

async fn connected(app: &Application, user: &User, workspace: uuid::Uuid) -> laravel::Result<uuid::Uuid> {
    app.post(format!("/w/{workspace}/publishing/connect"))
        .acting_as(user)
        .json(json!({}))
        .await
        .assert_ok();
    Ok(db::table("social_accounts")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("connected_by").eq(user.id))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("account"))
}

/// Turns a simulated account into one a provider answers for, read `checked` seconds ago.
async fn on_provider(account: uuid::Uuid, checked: Option<i64>) -> laravel::Result<()> {
    let at = checked.map(|ago| laravel::now().timestamp().as_second() - ago);
    db::table("social_accounts")
        .filter(col("id").eq(account))
        .update(values! { driver: "linkedin", delivery_target: "live", profile_checked_at: at })
        .await?;
    Ok(())
}

async fn checked_at(account: uuid::Uuid) -> laravel::Result<Option<i64>> {
    db::table("social_accounts")
        .filter(col("id").eq(account))
        .value::<Option<i64>>("profile_checked_at")
        .await
        .map(Option::flatten)
}

fn refresh_path(workspace: uuid::Uuid, account: uuid::Uuid) -> String {
    format!("/w/{workspace}/publishing/accounts/{account}/profile")
}

#[laravel::test]
async fn a_refresh_reads_only_stale_accounts_a_batch_at_a_time(app: Application) -> laravel::Result<()> {
    let mut stale = Vec::new();
    for index in 0..27 {
        let user = User::factory().create().await?;
        let workspace = create_workspace(&app, &user, &format!("Profiles {index}")).await?;
        let account = connected(&app, &user, workspace).await?;
        // Two never read, the rest read eight days ago.
        on_provider(account, (index >= 2).then_some(8 * DAY)).await?;
        stale.push(account);
    }
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Fresh").await?;
    let fresh = connected(&app, &owner, workspace).await?;
    on_provider(fresh, Some(DAY)).await?;
    let member = User::factory().create().await?;
    db::table("workspace_memberships")
        .insert(values! { workspace_id: workspace, user_id: member.id, role: "member" })
        .await?;
    let simulated = connected(&app, &member, workspace).await?;
    db::table("social_accounts")
        .filter(col("id").eq(simulated))
        .update(values! { profile_checked_at: Option::<i64>::None })
        .await?;

    profiles::refresh_due().await?;

    let now = laravel::now().timestamp().as_second();
    let mut claimed = 0;
    for account in &stale {
        if checked_at(*account).await?.is_some_and(|at| at >= now - 60) {
            claimed += 1;
        }
    }
    assert_eq!(claimed, 25, "one batch per run");
    for never_read in &stale[..2] {
        assert!(checked_at(*never_read).await?.is_some(), "never-read accounts go first");
    }
    assert!(
        checked_at(fresh).await?.is_some_and(|at| at < now - DAY + 60),
        "a fresh read waits"
    );
    assert_eq!(
        checked_at(simulated).await?,
        None,
        "the simulator has no profile to read"
    );

    // The next run takes the rest, and then nothing is due for a week.
    profiles::refresh_due().await?;
    for account in &stale {
        assert!(checked_at(*account).await?.is_some_and(|at| at >= now - 60));
    }
    Ok(())
}

#[laravel::test]
async fn a_picture_that_fails_asks_for_a_read_at_most_once_a_day(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Hints").await?;
    let elsewhere = create_workspace(&app, &outsider, "Hints elsewhere").await?;
    db::table("workspace_memberships")
        .insert(values! { workspace_id: workspace, user_id: member.id, role: "member" })
        .await?;
    let account = connected(&app, &owner, workspace).await?;

    // Read an hour ago: the ask is answered already.
    on_provider(account, Some(60 * 60)).await?;
    app.post(refresh_path(workspace, account))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_status(StatusCode::ACCEPTED);
    assert!(checked_at(account).await?.is_some());

    // Read two days ago: the ask puts it first in line.
    on_provider(account, Some(2 * DAY)).await?;
    app.post(refresh_path(workspace, account))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_status(StatusCode::ACCEPTED);
    assert_eq!(checked_at(account).await?, None);

    // Someone else's private account, or another workspace, is out of reach.
    on_provider(account, Some(2 * DAY)).await?;
    app.post(refresh_path(workspace, account))
        .acting_as(&member)
        .json(json!({}))
        .await
        .assert_not_found();
    app.post(refresh_path(elsewhere, account))
        .acting_as(&outsider)
        .json(json!({}))
        .await
        .assert_not_found();
    assert!(checked_at(account).await?.is_some());
    Ok(())
}
