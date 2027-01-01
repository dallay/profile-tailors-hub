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
        .value::<uuid::Uuid>("id")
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
        .value::<uuid::Uuid>("id")
        .await?
        .expect("first publication");
    let second = db::table("newsletter_publications")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("name").eq("Second publication"))
        .value::<uuid::Uuid>("id")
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
        .equals("campaigns.data.0.subject", "First issue");
    app.get(format!(
        "/w/{workspace}/newsletters?publicationId={first}&tab=subscribers"
    ))
    .acting_as(&owner)
    .await
    .assert_inertia()
    .equals("activePublication.id", first)
    .has_count("subscribers.data", 1)
    .equals("subscribers.data.0.email", "reader@example.test");
    app.get(format!("/w/{workspace}/newsletters?publicationId={second}&tab=drafts"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("activePublication.id", second)
        .has_count("campaigns.data", 1)
        .equals("campaigns.data.0.subject", "Second issue");
    app.get(format!(
        "/w/{workspace}/newsletters?publicationId={second}&tab=subscribers"
    ))
    .acting_as(&owner)
    .await
    .assert_inertia()
    .equals("activePublication.id", second)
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
        .value::<uuid::Uuid>("id")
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
            .value::<uuid::Uuid>("id")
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
        .value::<uuid::Uuid>("id")
        .await?
        .expect("newsletter issue");
    let subscriber = db::table("newsletter_subscribers")
        .filter(col("publication_id").eq(first))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("newsletter subscriber");
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_campaigns SET state='queued' WHERE id=$1")
            .bind(campaign)
            .statement()
            .await?;
        tx.query("INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,state,publication_id) SELECT $1,$2,'sent',publication_id FROM newsletter_campaigns WHERE id=$1")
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

#[laravel::test]
async fn newsletter_archive_hides_publications_of_archived_workspaces(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Archived newsletter archive"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Archived newsletter archive"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("newsletter workspace");

    app.post(format!("/w/{workspace}/newsletters/publications"))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([("name", "Archived Signals")])
        .await
        .assert_redirect();
    let publication = db::table("newsletter_publications")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("name").eq("Archived Signals"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("newsletter publication");

    app.post(format!(
        "/w/{workspace}/newsletters/subscribers?publicationId={publication}"
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([
        ("email", "archived-archive-reader@example.test"),
        ("consent_source", "Archive signup"),
        ("confirmed", "true"),
    ])
    .await
    .assert_redirect();
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns?publicationId={publication}"
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([("subject", "Archived issue"), ("body", "Public issue content")])
    .await
    .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("publication_id").eq(publication))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("newsletter issue");
    let subscriber = db::table("newsletter_subscribers")
        .filter(col("publication_id").eq(publication))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("newsletter subscriber");
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_campaigns SET state='queued' WHERE id=$1")
            .bind(campaign)
            .statement()
            .await?;
        tx.query(
            "INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,state,publication_id)
             SELECT $1,$2,'sent',publication_id FROM newsletter_campaigns WHERE id=$1",
        )
        .bind(campaign)
        .bind(subscriber)
        .statement()
        .await?;
        Ok(())
    })
    .await?;

    let archive_url = format!("/newsletters/publications/{publication}");
    app.get(&archive_url)
        .await
        .assert_inertia()
        .component("NewsletterArchive")
        .equals("publication.name", "Archived Signals")
        .has_count("issues", 1)
        .equals("issues.0.subject", "Archived issue");

    let workspace_actions = format!("/workspaces/{workspace}/actions");
    app.post(&workspace_actions)
        .acting_as(&owner)
        .json(json!({"action":"leave"}))
        .await
        .assert_ok();
    app.get(&archive_url).await.assert_not_found();

    app.post(&workspace_actions)
        .acting_as(&owner)
        .json(json!({"action":"restore"}))
        .await
        .assert_ok();
    app.get(&archive_url)
        .await
        .assert_inertia()
        .component("NewsletterArchive")
        .equals("publication.name", "Archived Signals")
        .has_count("issues", 1)
        .equals("issues.0.subject", "Archived issue");

    app.post(format!(
        "/w/{workspace}/newsletters/publications/{publication}/appearance"
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([
        ("name", "Archived Signals"),
        ("description", ""),
        ("accent_color", "#123456"),
        ("public_enabled", "false"),
    ])
    .await
    .assert_redirect();
    app.get(&archive_url).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn database_rejects_mixed_newsletter_scopes(_app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    assert_eq!(owner.id.get_version_num(), 7);
    db::transaction(async move |tx| {
        // Catch only FK violations. Any other error (or a successful insert) fails the test.
        tx.query(
            "DO $$
            DECLARE
                a uuid; b uuid; p uuid; q uuid; reader uuid; issue uuid;
                first_sequence uuid; second_sequence uuid; execution uuid; other_step uuid;
            BEGIN
                INSERT INTO workspaces(name,created_at,updated_at) VALUES('A',now(),now()) RETURNING id INTO a;
                INSERT INTO workspaces(name,created_at,updated_at) VALUES('B',now(),now()) RETURNING id INTO b;
                INSERT INTO newsletter_publications(workspace_id,name,created_at,updated_at)
                    VALUES(a,'P',1,1) RETURNING id INTO p;
                INSERT INTO newsletter_publications(workspace_id,name,created_at,updated_at)
                    VALUES(a,'Q',1,1) RETURNING id INTO q;
                INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at)
                    VALUES(a,p,'reader@example.test','signup',1) RETURNING id INTO reader;
                INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,created_at,updated_at)
                    VALUES(a,q,'Issue','Body',1,1) RETURNING id INTO issue;
                IF uuid_extract_version(issue) IS DISTINCT FROM 7 THEN RAISE EXCEPTION 'expected UUIDv7'; END IF;
                BEGIN
                    INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,publication_id) VALUES(issue,reader,q);
                    RAISE EXCEPTION 'cross-publication delivery accepted';
                EXCEPTION WHEN foreign_key_violation THEN NULL; END;
                BEGIN
                    INSERT INTO newsletter_provider_suppressions(workspace_id,subscriber_id,reason,created_at)
                        VALUES(b,reader,'bounced',1);
                    RAISE EXCEPTION 'cross-workspace suppression accepted';
                EXCEPTION WHEN foreign_key_violation THEN NULL; END;
                INSERT INTO newsletter_sequences(workspace_id,publication_id,name,trigger,created_at,updated_at)
                    VALUES(a,p,'First','subscriber_confirmed',1,1) RETURNING id INTO first_sequence;
                INSERT INTO newsletter_sequences(workspace_id,publication_id,name,trigger,created_at,updated_at)
                    VALUES(a,p,'Second','subscriber_confirmed',1,1) RETURNING id INTO second_sequence;
                INSERT INTO newsletter_sequence_runs(workspace_id,publication_id,sequence_id,subscriber_id,status,started_at)
                    VALUES(a,p,first_sequence,reader,'running',1) RETURNING id INTO execution;
                INSERT INTO newsletter_sequence_steps(sequence_id,publication_id,position,kind,delay_days,created_at)
                    VALUES(second_sequence,p,1,'wait',1,1) RETURNING id INTO other_step;
                UPDATE newsletter_campaigns SET publication_id=p WHERE id=issue;
                BEGIN
                    INSERT INTO newsletter_sequence_step_runs(run_id,step_id,campaign_id,sequence_id,publication_id)
                        VALUES(execution,other_step,issue,first_sequence,p);
                    RAISE EXCEPTION 'step from another sequence accepted';
                EXCEPTION WHEN foreign_key_violation THEN NULL; END;
            END $$",
        ).statement().await?;
        Ok(())
    }).await
}
