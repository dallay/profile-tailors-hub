use app::{models::User, routes::web::urls};
use laravel::{
    db::{self, col, values},
    prelude::*,
    testing::prelude::*,
};

mod newsletter_support;

async fn workspace_named(name: &str) -> laravel::Result<uuid::Uuid> {
    db::table("workspaces")
        .filter(col("name").eq(name))
        .value::<uuid::Uuid>("id")
        .await?
        .ok_or_else(|| laravel::Error::msg("workspace missing"))
}

#[laravel::test]
async fn only_workspace_owners_can_queue_campaigns_and_suppress_subscribers(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post(urls::create_workspace()?)
        .acting_as(&owner)
        .json(json!({"name":"Owner gated newsletters"}))
        .await
        .assert_ok();
    let workspace = workspace_named("Owner gated newsletters").await?;

    let member = User::factory().create().await?;
    db::table("workspace_memberships")
        .insert(values! {
            workspace_id: workspace,
            user_id: member.id,
            role: "member",
        })
        .await?;

    app.post(urls::newsletter_subscribers(workspace)?)
        .acting_as(&member)
        .header("X-Inertia", "true")
        .form([
            ("email", "member-added@example.test"),
            ("consent_source", "Signup form"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    app.post(urls::newsletter_campaigns(workspace)?)
        .acting_as(&member)
        .header("X-Inertia", "true")
        .form([("subject", "Member draft"), ("body", "Draft body")])
        .await
        .assert_redirect();

    let campaign = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();
    let subscriber = db::table("newsletter_subscribers")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .unwrap();

    app.post(urls::newsletter_campaign_send(workspace, campaign)?)
        .acting_as(&member)
        .header("X-Inertia", "true")
        .form([("revision", "1"), ("review", "none"), ("acknowledged", "true")])
        .await
        .assert_forbidden();
    app.post(urls::newsletter_subscriber_unsubscribe(workspace, subscriber)?)
        .acting_as(&member)
        .header("X-Inertia", "true")
        .await
        .assert_forbidden();

    let review = newsletter_support::review_token(&app, &owner, workspace, campaign)
        .await
        .expect("an owner gets a review token");
    app.post(urls::newsletter_campaign_send(workspace, campaign)?)
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([("revision", "1"), ("review", review.as_str()), ("acknowledged", "true")])
        .await
        .assert_redirect();
    Ok(())
}

#[laravel::test]
async fn only_workspace_owners_can_read_the_subscriber_list(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post(urls::create_workspace()?)
        .acting_as(&owner)
        .json(json!({"name":"Owner gated subscriber list"}))
        .await
        .assert_ok();
    let workspace = workspace_named("Owner gated subscriber list").await?;

    let member = User::factory().create().await?;
    db::table("workspace_memberships")
        .insert(values! {
            workspace_id: workspace,
            user_id: member.id,
            role: "member",
        })
        .await?;

    app.post(urls::newsletter_subscribers(workspace)?)
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([
            ("email", "private@example.test"),
            ("consent_source", "Signup form"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();

    let subscribers_url = format!("{}?tab=subscribers", urls::newsletter_index(workspace)?);
    let member_response = app.get(&subscribers_url).acting_as(&member).await;
    member_response.assert_ok();
    assert!(
        !member_response.text().contains("private@example.test"),
        "a member must not receive subscriber data"
    );

    let owner_response = app.get(&subscribers_url).acting_as(&owner).await;
    owner_response.assert_ok();
    assert!(
        owner_response.text().contains("private@example.test"),
        "the owner must receive subscriber data"
    );
    Ok(())
}

#[laravel::test]
async fn workspace_members_keep_newsletter_read_and_draft_access(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post(urls::create_workspace()?)
        .acting_as(&owner)
        .json(json!({"name":"Member newsletter access"}))
        .await
        .assert_ok();
    let workspace = workspace_named("Member newsletter access").await?;

    let member = User::factory().create().await?;
    db::table("workspace_memberships")
        .insert(values! {
            workspace_id: workspace,
            user_id: member.id,
            role: "member",
        })
        .await?;

    app.get(urls::newsletter_index(workspace)?)
        .acting_as(&member)
        .await
        .assert_ok();
    app.post(urls::newsletter_campaigns(workspace)?)
        .acting_as(&member)
        .header("X-Inertia", "true")
        .form([("subject", "Member draft"), ("body", "Draft body")])
        .await
        .assert_redirect();
    Ok(())
}
