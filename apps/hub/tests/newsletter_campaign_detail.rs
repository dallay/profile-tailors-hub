use app::models::User;
use laravel::{
    db::{self, col, values},
    testing::prelude::*,
};

mod newsletter_support;

async fn workspace_with_owner(app: &Application, owner: &User, name: &str) -> laravel::Result<uuid::Uuid> {
    app.post("/workspaces")
        .acting_as(owner)
        .json(json!({ "name": name }))
        .await
        .assert_ok();
    Ok(db::table("workspaces")
        .filter(col("name").eq(name))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("workspace"))
}

async fn publication_named(workspace: uuid::Uuid, name: &str) -> laravel::Result<uuid::Uuid> {
    Ok(db::table("newsletter_publications")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("name").eq(name))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("publication"))
}

async fn campaign_titled(workspace: uuid::Uuid, subject: &str) -> laravel::Result<uuid::Uuid> {
    Ok(db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("subject").eq(subject))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("campaign"))
}

#[laravel::test]
async fn a_campaign_detail_shows_one_record_to_every_member_of_its_workspace(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = workspace_with_owner(&app, &owner, "Campaign detail").await?;
    let member = User::factory().create().await?;
    db::table("workspace_memberships")
        .insert(values! { workspace_id: workspace, user_id: member.id, role: "member" })
        .await?;
    for name in ["Main letter", "Second letter"] {
        app.post(format!("/w/{workspace}/newsletters/publications"))
            .acting_as(&owner)
            .header("X-Inertia", "true")
            .form([("name", name)])
            .await
            .assert_redirect();
    }
    let main = publication_named(workspace, "Main letter").await?;
    let second = publication_named(workspace, "Second letter").await?;

    app.post(format!("/w/{workspace}/newsletters/subscribers?publicationId={second}"))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([
            ("email", "reader@example.test"),
            ("consent_source", "Synthetic signup"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    app.post(format!("/w/{workspace}/newsletters/campaigns?publicationId={main}"))
        .acting_as(&member)
        .header("X-Inertia", "true")
        .form([("subject", "Member draft"), ("body", "First line\nSecond line")])
        .await
        .assert_redirect();
    app.post(format!("/w/{workspace}/newsletters/campaigns?publicationId={second}"))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([("subject", "Queued issue"), ("body", "Queued body")])
        .await
        .assert_redirect();
    let draft = campaign_titled(workspace, "Member draft").await?;
    let queued = campaign_titled(workspace, "Queued issue").await?;
    let review = newsletter_support::review_token(&app, &owner, workspace, queued)
        .await
        .expect("an owner gets a review token");
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns/{queued}/send?publicationId={second}"
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([("revision", "1"), ("review", review.as_str()), ("acknowledged", "true")])
    .await
    .assert_redirect();

    for user in [&owner, &member] {
        app.get(format!("/w/{workspace}/newsletters/campaigns/{draft}"))
            .acting_as(user)
            .await
            .assert_inertia()
            .component("NewsletterCampaign")
            .equals("activePublication.id", main)
            .equals("campaign.id", draft)
            .equals("campaign.subject", "Member draft")
            .equals("campaign.body", "First line\nSecond line")
            .equals("campaign.state", "draft")
            .equals("campaign.revision", 1)
            .equals("campaign.deliveries.pending", 0);
    }

    // The record opens under its own publication, whichever publication the sidebar last showed.
    app.get(format!("/w/{workspace}/newsletters/campaigns/{queued}"))
        .acting_as(&member)
        .await
        .assert_inertia()
        .equals("activePublication.id", second)
        .equals("campaign.state", "queued")
        .equals("campaign.deliveries.pending", 1)
        .equals("campaign.deliveries.sent", 0)
        .equals("campaign.deliveries.uncertain", 0)
        .equals("campaign.deliveries.failed", 0)
        .equals("campaign.deliveries.suppressed", 0);
    app.get(format!(
        "/w/{workspace}/newsletters/campaigns/{queued}?publicationId={second}"
    ))
    .acting_as(&owner)
    .await
    .assert_inertia()
    .equals("campaign.id", queued);
    Ok(())
}

#[laravel::test]
async fn a_campaign_detail_never_opens_outside_its_workspace_or_publication(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = workspace_with_owner(&app, &owner, "Detail scope").await?;
    let outsider = User::factory().create().await?;
    let elsewhere = workspace_with_owner(&app, &outsider, "Detail elsewhere").await?;

    app.post(format!("/w/{workspace}/newsletters/campaigns"))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([("subject", "Scoped draft"), ("body", "Body")])
        .await
        .assert_redirect();
    app.post(format!("/w/{elsewhere}/newsletters/campaigns"))
        .acting_as(&outsider)
        .header("X-Inertia", "true")
        .form([("subject", "Other workspace draft"), ("body", "Body")])
        .await
        .assert_redirect();
    app.post(format!("/w/{workspace}/newsletters/publications"))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([("name", "Other letter")])
        .await
        .assert_redirect();
    let draft = campaign_titled(workspace, "Scoped draft").await?;
    let foreign = campaign_titled(elsewhere, "Other workspace draft").await?;
    let other_publication = publication_named(workspace, "Other letter").await?;

    app.get(format!("/w/{workspace}/newsletters/campaigns/{foreign}"))
        .acting_as(&owner)
        .await
        .assert_not_found();
    app.get(format!("/w/{workspace}/newsletters/campaigns/{draft}"))
        .acting_as(&outsider)
        .await
        .assert_not_found();
    app.get(format!(
        "/w/{workspace}/newsletters/campaigns/{draft}?publicationId={other_publication}"
    ))
    .acting_as(&owner)
    .await
    .assert_not_found();
    app.get(format!("/w/{workspace}/newsletters/campaigns/{}", uuid::Uuid::new_v4()))
        .acting_as(&owner)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn opening_a_campaign_selects_its_workspace_for_the_dashboard_and_switcher(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let first = workspace_with_owner(&app, &owner, "Detail first space").await?;
    let second = workspace_with_owner(&app, &owner, "Detail second space").await?;
    app.post(format!("/w/{second}/newsletters/campaigns"))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([("subject", "Second space draft"), ("body", "Body")])
        .await
        .assert_redirect();
    let draft = campaign_titled(second, "Second space draft").await?;

    // The dashboard opens the selected workspace, as it does after the issue lists.
    app.get(format!("/w/{second}/newsletters/campaigns/{draft}"))
        .acting_as(&owner)
        .await
        .assert_session_has("active_workspace_id", second);
    // The workspace switcher in the sidebar posts with this page's CSRF token.
    app.get(format!("/w/{second}/newsletters/campaigns/{draft}"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has("csrfToken");
    // A read that fails selects nothing.
    app.get(format!("/w/{first}/newsletters/campaigns/{draft}"))
        .acting_as(&owner)
        .await
        .assert_not_found()
        .assert_session_missing("active_workspace_id");
    Ok(())
}
