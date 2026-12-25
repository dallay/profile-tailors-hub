use laravel::{
    db::{self, col},
    testing::prelude::*,
};

mod newsletter_support;
use newsletter_support::{Fixture, fixture, refused_rollback};

#[path = "../database/migrations/2026_12_28_000000_newsletter_publication_language.rs"]
mod publication_language_migration;

const ROLLBACK: &str = include_str!("../database/rollbacks/newsletter_publication_language.sql");
const MIGRATION: &str = "2026_12_28_000000_newsletter_publication_language";
/// The rollback is for this migration only; inside the abandoned transaction, forget later ones.
const FORGET_LATER: &str =
    "DELETE FROM migrations WHERE migration > '2026_12_28_000000_newsletter_publication_language'";

fn appearance_url(f: &Fixture, publication: uuid::Uuid) -> String {
    format!(
        "/w/{}/newsletters/publications/{publication}/appearance?publicationId={publication}",
        f.workspace
    )
}

async fn save_language(
    app: &Application,
    user: &app::models::User,
    f: &Fixture,
    language: &str,
) -> laravel::testing::TestResponse {
    app.post(appearance_url(f, f.main))
        .acting_as(user)
        .json(json!({
            "name": "Main letter",
            "description": "Synthetic letters.",
            "accent_color": "#123456",
            "public_enabled": false,
            "language": language,
        }))
        .await
}

async fn language(publication: uuid::Uuid) -> laravel::Result<Option<String>> {
    Ok(db::table("newsletter_publications")
        .filter(col("id").eq(publication))
        .value::<Option<String>>("language")
        .await?
        .flatten())
}

async fn block_issue(app: &Application, f: &Fixture) -> laravel::Result<uuid::Uuid> {
    app.post(format!(
        "/w/{}/newsletters/campaigns?publicationId={}",
        f.workspace, f.main
    ))
    .acting_as(&f.member)
    .json(json!({
        "subject": "Language letter",
        "format": "blocks",
        "document": { "version": 1, "blocks": [{ "type": "paragraph", "text": "Hola" }] },
    }))
    .await
    .assert_redirect();
    Ok(db::table("newsletter_campaigns")
        .filter(col("subject").eq("Language letter"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("issue"))
}

async fn preview_language(app: &Application, f: &Fixture, id: uuid::Uuid) -> String {
    let response = app
        .get(format!(
            "/w/{}/newsletters/campaigns/{id}?publicationId={}",
            f.workspace, f.main
        ))
        .acting_as(&f.member)
        .await;
    let page = response.assert_inertia();
    let html = page.prop("campaign.preview.html");
    let html = html.and_then(|html| html.as_str()).expect("an email preview");
    html.split_once("<head>").expect("a document").0.to_owned()
}

#[laravel::test]
async fn an_owner_sets_the_publication_language_and_its_email_html_declares_it(
    app: Application,
) -> laravel::Result<()> {
    let f = fixture(&app, "Language set").await?;
    let id = block_issue(&app, &f).await?;

    // Nobody chose a language for an existing or new publication, so the HTML stays undetermined.
    assert_eq!(language(f.main).await?, None);
    assert_eq!(
        preview_language(&app, &f, id).await,
        "<!DOCTYPE html><html lang=\"und\">"
    );

    save_language(&app, &f.owner, &f, "es").await.assert_redirect();
    assert_eq!(language(f.main).await?.as_deref(), Some("es"));
    assert_eq!(language(f.second).await?, None, "only the chosen publication");
    assert_eq!(
        preview_language(&app, &f, id).await,
        "<!DOCTYPE html><html lang=\"es\">"
    );
    app.get(format!(
        "/w/{}/newsletters?publicationId={}&tab=appearance",
        f.workspace, f.main
    ))
    .acting_as(&f.owner)
    .await
    .assert_inertia()
    .equals("activePublication.language", "es");

    // Choosing "Not set" again clears it.
    save_language(&app, &f.owner, &f, "").await.assert_redirect();
    assert_eq!(language(f.main).await?, None);
    assert_eq!(
        preview_language(&app, &f, id).await,
        "<!DOCTYPE html><html lang=\"und\">"
    );
    Ok(())
}

#[laravel::test]
async fn only_an_owner_of_the_workspace_sets_a_supported_language(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Language guarded").await?;
    let other = fixture(&app, "Language elsewhere").await?;
    save_language(&app, &f.owner, &f, "en").await.assert_redirect();

    // A language the HTML can't declare, or anything injected, is refused and changes nothing.
    for refused in ["fr", "EN-us", "\"><script>", "e"] {
        save_language(&app, &f.owner, &f, refused)
            .await
            .assert_invalid(&["language"]);
        assert_eq!(language(f.main).await?.as_deref(), Some("en"), "{refused}");
    }
    // Members don't change publication settings; another workspace's owner can't reach it.
    save_language(&app, &f.member, &f, "es").await.assert_forbidden();
    save_language(&app, &other.owner, &f, "es").await.assert_not_found();
    assert_eq!(language(f.main).await?.as_deref(), Some("en"));

    // The database refuses an unsupported language even without the form.
    let outcome = db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_publications SET language='fr' WHERE id=$1")
            .bind(f.second)
            .statement()
            .await?;
        Ok(())
    })
    .await;
    assert!(outcome.is_err(), "check constraint");
    Ok(())
}

async fn description(publication: uuid::Uuid) -> laravel::Result<Option<String>> {
    db::table("newsletter_publications")
        .filter(col("id").eq(publication))
        .value::<String>("description")
        .await
}

/// The Appearance form as the page posts it: every field, with the description as it stands.
async fn save_form(
    app: &Application,
    f: &Fixture,
    description: &str,
    language: &str,
) -> laravel::testing::TestResponse {
    app.post(appearance_url(f, f.main))
        .acting_as(&f.owner)
        .header("X-Inertia", "true")
        .form([
            ("name", "Main letter"),
            ("description", description),
            ("accent_color", "#123456"),
            ("public_enabled", "false"),
            ("language", language),
        ])
        .await
}

#[laravel::test]
async fn the_description_stays_optional_when_an_owner_sets_the_language(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Language blank description").await?;
    // A new publication starts with the column's default, an empty description.
    assert_eq!(description(f.main).await?.as_deref(), Some(""));

    // The page posts the blank description as it is; the language is saved and nothing else moves.
    let response = save_form(&app, &f, "", "es").await;
    response.assert_redirect();
    assert_eq!(language(f.main).await?.as_deref(), Some("es"));
    assert_eq!(description(f.main).await?.as_deref(), Some(""));
    // Clearing the language works the same way.
    save_form(&app, &f, "", "").await.assert_redirect();
    assert_eq!(language(f.main).await?, None);
    assert_eq!(description(f.main).await?.as_deref(), Some(""));

    // A description that is set is kept exactly, and an owner may still clear it.
    save_form(&app, &f, "Synthetic letters.", "en").await.assert_redirect();
    assert_eq!(description(f.main).await?.as_deref(), Some("Synthetic letters."));
    assert_eq!(language(f.main).await?.as_deref(), Some("en"));
    save_form(&app, &f, "", "en").await.assert_redirect();
    assert_eq!(description(f.main).await?.as_deref(), Some(""));

    // The length limit still applies, and a refused save changes nothing.
    app.post(appearance_url(&f, f.main))
        .acting_as(&f.owner)
        .json(json!({
            "name": "Main letter",
            "description": "d".repeat(501),
            "accent_color": "#123456",
            "public_enabled": false,
            "language": "es",
        }))
        .await
        .assert_invalid(&["description"]);
    assert_eq!(language(f.main).await?.as_deref(), Some("en"));
    assert_eq!(description(f.main).await?.as_deref(), Some(""));
    Ok(())
}

async fn refused(prepare: &'static str) -> String {
    refused_rollback(FORGET_LATER, ROLLBACK, prepare).await
}

#[laravel::test]
async fn the_rollback_drops_the_column_while_no_language_is_set_and_reapplies(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Language rollback").await?;
    let main = f.main;
    let outcome = db::transaction(async move |tx| {
        tx.query(FORGET_LATER).statement().await?;
        tx.query(ROLLBACK).statement().await?;
        let columns = tx
            .query("SELECT count(*) FROM information_schema.columns WHERE table_name='newsletter_publications' AND column_name='language'")
            .scalar::<i64>()
            .await?;
        assert_eq!(columns, Some(0), "column dropped");
        let recorded = tx
            .query("SELECT count(*) FROM migrations WHERE migration=$1")
            .bind(MIGRATION)
            .scalar::<i64>()
            .await?;
        assert_eq!(recorded, Some(0), "so the next deploy applies it again");
        let name = tx
            .query("SELECT name FROM newsletter_publications WHERE id=$1")
            .bind(main)
            .scalar::<String>()
            .await?;
        assert_eq!(name.as_deref(), Some("Main letter"), "the publication is untouched");

        publication_language_migration::migrate(tx).await?;
        let unset = tx
            .query("SELECT language IS NULL FROM newsletter_publications WHERE id=$1")
            .bind(main)
            .scalar::<bool>()
            .await?;
        assert_eq!(unset, Some(true), "reapplied, still without a language");
        Err::<(), _>(laravel::Error::msg("abandon the rollback"))
    })
    .await;
    let error = outcome.expect_err("abandoned").to_string();
    assert!(error.contains("abandon the rollback"), "{error}");
    assert_eq!(language(f.main).await?, None);
    Ok(())
}

#[laravel::test]
async fn the_rollback_refuses_once_a_language_is_chosen(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Language chosen").await?;
    save_language(&app, &f.owner, &f, "es").await.assert_redirect();
    let message = refused("").await;
    assert!(message.contains("some publications have a language"), "{message}");
    assert_eq!(language(f.main).await?.as_deref(), Some("es"));
    Ok(())
}

#[laravel::test]
async fn the_rollback_refuses_after_a_later_migration_or_when_not_recorded(_app: Application) -> laravel::Result<()> {
    let message = refused("INSERT INTO migrations(migration,batch) VALUES('2099_01_01_000000_later_step',999)").await;
    assert!(message.contains("a later migration is recorded"), "{message}");
    let message =
        refused("DELETE FROM migrations WHERE migration='2026_12_28_000000_newsletter_publication_language'").await;
    assert!(message.contains("not recorded as applied"), "{message}");
    Ok(())
}
