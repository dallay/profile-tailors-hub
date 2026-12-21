use app::models::User;
use laravel::{
    db::{self, col},
    testing::prelude::*,
};

#[laravel::test]
async fn newsletter_publications_isolate_issues_and_subscribers(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Newsletter publication isolation"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Newsletter publication isolation"))
        .value::<u64>("id")
        .await?
        .expect("newsletter workspace");

    for name in ["First publication", "Second publication"] {
        app.post(format!("/w/{workspace}/newsletters/publications"))
            .acting_as(&owner)
            .header("X-Inertia", "true")
            .form([("name", name)])
            .await
            .assert_redirect();
    }
    let first = db::table("newsletter_publications")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("name").eq("First publication"))
        .value::<u64>("id")
        .await?
        .expect("first publication");
    let second = db::table("newsletter_publications")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("name").eq("Second publication"))
        .value::<u64>("id")
        .await?
        .expect("second publication");

    for (publication, subject, consent_source, template_body) in [
        (first, "First issue", "First signup", "First template body"),
        (second, "Second issue", "Second signup", "Second template body"),
    ] {
        app.post(format!(
            "/w/{workspace}/newsletters/campaigns?publicationId={publication}"
        ))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([("subject", subject), ("body", "Issue content")])
        .await
        .assert_redirect();
        app.post(format!(
            "/w/{workspace}/newsletters/subscribers?publicationId={publication}"
        ))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([
            ("email", "reader@example.test"),
            ("consent_source", consent_source),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
        app.post(format!(
            "/w/{workspace}/newsletters/templates?publicationId={publication}"
        ))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([("name", "Welcome"), ("subject", subject), ("body", template_body)])
        .await
        .assert_redirect();
        app.post(format!(
            "/w/{workspace}/newsletters/segments?publicationId={publication}"
        ))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([
            ("name", "Confirmed signup"),
            ("status", "subscribed"),
            ("consent_source", consent_source),
        ])
        .await
        .assert_redirect();
    }

    app.get(format!("/w/{workspace}/newsletters?publicationId={first}&tab=drafts"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Newsletters")
        .equals("activePublication.id", first)
        .has_count("campaigns.data", 1)
        .equals("campaigns.data.0.subject", "First issue")
        .has_count("subscribers.data", 1)
        .equals("subscribers.data.0.email", "reader@example.test");
    app.get(format!("/w/{workspace}/newsletters?publicationId={second}&tab=drafts"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("activePublication.id", second)
        .has_count("campaigns.data", 1)
        .equals("campaigns.data.0.subject", "Second issue")
        .has_count("subscribers.data", 1)
        .equals("subscribers.data.0.email", "reader@example.test");
    app.get(format!(
        "/w/{workspace}/newsletters?publicationId={first}&tab=templates"
    ))
    .acting_as(&owner)
    .await
    .assert_inertia()
    .has_count("templates", 1)
    .equals("templates.0.body", "First template body");
    app.get(format!(
        "/w/{workspace}/newsletters?publicationId={second}&tab=templates"
    ))
    .acting_as(&owner)
    .await
    .assert_inertia()
    .has_count("templates", 1)
    .equals("templates.0.body", "Second template body");
    app.get(format!("/w/{workspace}/newsletters?publicationId={first}&tab=segments"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("segments", 1)
        .equals("segments.0.subscriberCount", 1);
    app.get(format!(
        "/w/{workspace}/newsletters?publicationId={second}&tab=segments"
    ))
    .acting_as(&owner)
    .await
    .assert_inertia()
    .has_count("segments", 1)
    .equals("segments.0.subscriberCount", 1);
    Ok(())
}

#[laravel::test]
async fn newsletter_archive_uses_publication_appearance_and_only_sent_issues(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Newsletter archive"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Newsletter archive"))
        .value::<u64>("id")
        .await?
        .expect("newsletter workspace");
    let mut publications = Vec::new();
    for name in ["Archive one", "Archive two"] {
        app.post(format!("/w/{workspace}/newsletters/publications"))
            .acting_as(&owner)
            .header("X-Inertia", "true")
            .form([("name", name)])
            .await
            .assert_redirect();
        let publication = db::table("newsletter_publications")
            .filter(col("workspace_id").eq(workspace))
            .filter(col("name").eq(name))
            .value::<u64>("id")
            .await?
            .expect("newsletter publication");
        publications.push(publication);
    }
    let first = publications[0];
    let second = publications[1];

    app.post(format!("/w/{workspace}/newsletters/subscribers?publicationId={first}"))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([
            ("email", "archive-reader@example.test"),
            ("consent_source", "Archive signup"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    app.post(format!("/w/{workspace}/newsletters/campaigns?publicationId={first}"))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([("subject", "Published issue"), ("body", "Public issue content")])
        .await
        .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("publication_id").eq(first))
        .value::<u64>("id")
        .await?
        .expect("newsletter issue");
    let subscriber = db::table("newsletter_subscribers")
        .filter(col("publication_id").eq(first))
        .value::<u64>("id")
        .await?
        .expect("newsletter subscriber");
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_campaigns SET state='queued' WHERE id=$1")
            .bind(campaign)
            .statement()
            .await?;
        tx.query("INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,state) VALUES($1,$2,'sent')")
            .bind(campaign)
            .bind(subscriber)
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    app.post(format!("/w/{workspace}/newsletters/publications/{first}/appearance"))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([
            ("name", "Backend Signals"),
            ("description", "A public archive for the first publication."),
            ("accent_color", "#123456"),
            ("public_enabled", "true"),
        ])
        .await
        .assert_redirect();

    app.get(format!("/newsletters/publications/{first}"))
        .await
        .assert_inertia()
        .component("NewsletterArchive")
        .equals("publication.name", "Backend Signals")
        .equals("publication.accentColor", "#123456")
        .has_count("issues", 1)
        .equals("issues.0.subject", "Published issue");
    app.get(format!("/newsletters/publications/{second}"))
        .await
        .assert_inertia()
        .equals("issues", json!([]));
    Ok(())
}
