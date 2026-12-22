use app::models::User;
use laravel::{
    db::{self, col},
    testing::prelude::*,
};

#[laravel::test]
async fn newsletter_active_sequence_starts_once_when_a_subscriber_is_confirmed(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({"name":"Newsletter sequences"}))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq("Newsletter sequences"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("newsletter workspace");
    app.get(format!("/w/{workspace}/newsletters"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Newsletters");
    let publication = db::table("newsletter_publications")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("main publication");

    app.post(format!(
        "/w/{workspace}/newsletters/templates?publicationId={publication}"
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([
        ("name", "Welcome email"),
        ("subject", "Welcome"),
        ("body", "Welcome to our publication."),
    ])
    .await
    .assert_redirect();
    let template = db::table("newsletter_templates")
        .filter(col("publication_id").eq(publication))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("welcome template");
    let template_id = template.to_string();

    app.post(format!(
        "/w/{workspace}/newsletters/sequences?publicationId={publication}"
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([
        ("name", "Welcome series"),
        ("steps[0][kind]", "email"),
        ("steps[0][template_id]", &template_id),
        ("steps[0][delay_days]", "0"),
        ("steps[1][kind]", "wait"),
        ("steps[1][delay_days]", "3"),
    ])
    .await
    .assert_redirect();
    let sequence = db::table("newsletter_sequences")
        .filter(col("publication_id").eq(publication))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("welcome series");
    assert_eq!(
        db::table("newsletter_sequence_steps")
            .filter(col("sequence_id").eq(sequence))
            .count()
            .await?,
        2
    );
    assert_eq!(
        db::table("newsletter_sequences")
            .filter(col("id").eq(sequence))
            .value::<String>("status")
            .await?
            .as_deref(),
        Some("draft"),
    );

    app.post(format!(
        "/w/{workspace}/newsletters/subscribers?publicationId={publication}"
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([
        ("email", "early@example.test"),
        ("consent_source", "Confirmed signup"),
        ("confirmed", "true"),
    ])
    .await
    .assert_redirect();
    assert_eq!(db::table("newsletter_sequence_runs").count().await?, 0);

    app.post(format!(
        "/w/{workspace}/newsletters/sequences/{sequence}/status?publicationId={publication}"
    ))
    .acting_as(&owner)
    .header("X-Inertia", "true")
    .form([("status", "active")])
    .await
    .assert_redirect();
    let mail = laravel::mail::fake();
    app.post(format!(
        "/newsletters/subscribe/{workspace}?publicationId={publication}"
    ))
    .form([("email", "new-reader@example.test"), ("consent", "true")])
    .await
    .assert_redirect();
    assert_eq!(db::table("newsletter_sequence_runs").count().await?, 0);
    let captured = std::sync::Mutex::new(String::new());
    mail.assert_queued_where::<laravel::mail::Message>(|queued| {
        let token = queued
            .text()
            .and_then(|text| text.split("/newsletters/confirm/").nth(1))
            .and_then(|part| part.split_whitespace().next());
        if let Some(token) = token {
            *captured.lock().unwrap() = token.to_owned();
            true
        } else {
            false
        }
    });
    let token = captured.into_inner().unwrap();
    app.post(app::routes::web::urls::newsletter_confirm(&token)?)
        .await
        .assert_redirect();
    let subscriber = db::table("newsletter_subscribers")
        .filter(col("publication_id").eq(publication))
        .filter(col("email").eq("new-reader@example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("confirmed subscriber");
    assert_eq!(
        db::table("newsletter_sequence_runs")
            .filter(col("sequence_id").eq(sequence))
            .filter(col("subscriber_id").eq(subscriber))
            .value::<String>("status")
            .await?
            .as_deref(),
        Some("waiting"),
    );
    assert_eq!(db::table("newsletter_sequence_step_runs").count().await?, 1);
    Ok(())
}
