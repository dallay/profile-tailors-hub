//! Slice P1-8 (`docs/evidence/newsletter-core-sdd.md`, decision D9): two-step owner-only CSV
//! subscriber import with dry-run preview, batch consent attestation, durable background job
//! execution, suppression/opt-out rechecks, replay safety, and rollback verification.

use app::models::User;
use laravel::{
    db::{self, col, values},
    http::client::Attachment,
    testing::prelude::*,
};

mod newsletter_support;
use newsletter_support::{Fixture, fixture, refused_rollback};

#[path = "../database/migrations/2026_12_31_010000_newsletter_subscriber_imports.rs"]
mod subscriber_imports_migration;

const ROLLBACK: &str = include_str!("../database/rollbacks/newsletter_subscriber_imports.sql");
const MIGRATION: &str = "2026_12_31_010000_newsletter_subscriber_imports";
const FORGET_LATER: &str = "DELETE FROM migrations WHERE migration > '2026_12_31_010000_newsletter_subscriber_imports'";

fn preview_url(f: &Fixture, publication: uuid::Uuid) -> String {
    format!(
        "/w/{}/newsletters/subscriber-imports/preview?publicationId={publication}",
        f.workspace
    )
}

fn imports_url(f: &Fixture, publication: uuid::Uuid) -> String {
    format!(
        "/w/{}/newsletters/subscriber-imports?publicationId={publication}",
        f.workspace
    )
}

fn import_detail_url(f: &Fixture, publication: uuid::Uuid, id: &str) -> String {
    format!(
        "/w/{}/newsletters/subscriber-imports/{id}?publicationId={publication}",
        f.workspace
    )
}

fn import_errors_url(f: &Fixture, publication: uuid::Uuid, id: &str) -> String {
    format!(
        "/w/{}/newsletters/subscriber-imports/{id}/errors?publicationId={publication}",
        f.workspace
    )
}

async fn upload_preview(
    app: &Application,
    user: &User,
    url: String,
    csv: &str,
    file_name: &str,
) -> laravel::testing::TestResponse {
    app.post(url)
        .acting_as(user)
        .attach("file", Attachment::from_data(csv.as_bytes().to_vec(), file_name))
        .await
}

#[laravel::test]
async fn owner_can_preview_map_columns_and_import_synthetic_csv_above_single_throttle(
    app: Application,
) -> laravel::Result<()> {
    let f = fixture(&app, "CSV Import Bulk").await?;
    let mail = laravel::mail::fake();

    // 35 eligible synthetic rows (above the 30/min single-subscriber throttle) + 1 duplicate + 1 invalid.
    let mut csv = String::from("contact_email,member_state,tier\n");
    for i in 1..=35 {
        csv.push_str(&format!("  Reader{i}@Example.Test ,active,free\n"));
    }
    csv.push_str("reader1@example.test,active,free\n");
    csv.push_str("not-an-email,active,free\n");

    let url = format!(
        "{}&email_column=contact_email&status_column=member_state",
        preview_url(&f, f.main)
    );
    let preview_response = upload_preview(&app, &f.owner, url, &csv, "ghost-export.csv").await;
    preview_response.assert_ok();
    let preview = preview_response.json();

    assert_eq!(preview["emailColumn"], "contact_email");
    assert_eq!(preview["statusColumn"], "member_state");
    assert_eq!(preview["counts"]["total"], 37);
    assert_eq!(preview["counts"]["eligible"], 35);
    assert_eq!(preview["counts"]["duplicateInFile"], 1);
    assert_eq!(preview["counts"]["invalidEmail"], 1);
    assert_eq!(preview["counts"]["imported"], 0);

    // Dry-run preview must write zero subscriber rows.
    assert_eq!(
        db::table("newsletter_subscribers")
            .filter(col("publication_id").eq(f.main))
            .count()
            .await?,
        0
    );

    let token = preview["previewToken"].as_str().expect("preview token").to_owned();
    let commit_response = app
        .post(imports_url(&f, f.main))
        .acting_as(&f.owner)
        .json(json!({
            "preview_token": token,
            "consent_source": "Migrated from Ghost export with verified opt-in records",
            "confirmed": true,
        }))
        .await;
    commit_response.assert_status(202);
    let job = commit_response.json();
    let job_id = job["id"].as_str().expect("job id");

    assert_eq!(job["status"], "completed");
    assert_eq!(job["counts"]["imported"], 35);
    assert_eq!(job["counts"]["processed"], 35);
    assert_eq!(job["counts"]["duplicateInFile"], 1);
    assert_eq!(job["counts"]["invalidEmail"], 1);

    // All 35 normalized addresses are subscribed in the target publication only.
    assert_eq!(
        db::table("newsletter_subscribers")
            .filter(col("publication_id").eq(f.main))
            .filter(col("status").eq("subscribed"))
            .count()
            .await?,
        35
    );
    assert_eq!(
        db::table("newsletter_subscribers")
            .filter(col("publication_id").eq(f.second))
            .count()
            .await?,
        0
    );
    let sample_email = db::table("newsletter_subscribers")
        .filter(col("publication_id").eq(f.main))
        .filter(col("email").eq("reader1@example.test"))
        .value::<String>("consent_source")
        .await?;
    assert_eq!(
        sample_email.as_deref(),
        Some("Migrated from Ghost export with verified opt-in records")
    );

    // Staged CSV payload must be purged after completion.
    let staged_left = db::transaction(async move |tx| {
        tx.query("SELECT count(*) FROM newsletter_subscriber_imports WHERE staged_payload IS NOT NULL")
            .scalar::<i64>()
            .await
    })
    .await?;
    assert_eq!(staged_left, Some(0));

    // Downloadable error CSV includes the duplicate and invalid rows.
    let errors_csv = app.get(import_errors_url(&f, f.main, job_id)).acting_as(&f.owner).await;
    errors_csv.assert_ok();
    let body = errors_csv.text();
    assert!(body.starts_with("row,email,reason\n"), "{body}");
    assert!(body.contains("reader1@example.test,duplicate_in_file"), "{body}");
    assert!(body.contains("not-an-email,invalid_email"), "{body}");

    // Zero outgoing emails were sent.
    mail.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn commit_without_consent_statement_or_permission_fails_with_422_and_writes_zero_rows(
    app: Application,
) -> laravel::Result<()> {
    let f = fixture(&app, "CSV Import Consent").await?;
    let csv = "email,status\nconsent-check@example.test,active\n";
    let preview = upload_preview(&app, &f.owner, preview_url(&f, f.main), csv, "list.csv")
        .await
        .assert_ok()
        .json();
    let token = preview["previewToken"].as_str().expect("token").to_owned();

    // Blank consent statement -> 422.
    app.post(imports_url(&f, f.main))
        .acting_as(&f.owner)
        .json(json!({
            "preview_token": token,
            "consent_source": "   ",
            "confirmed": true,
        }))
        .await
        .assert_invalid(&["consent_source"]);

    // Over 500 characters -> 422.
    app.post(imports_url(&f, f.main))
        .acting_as(&f.owner)
        .json(json!({
            "preview_token": token,
            "consent_source": "c".repeat(501),
            "confirmed": true,
        }))
        .await
        .assert_invalid(&["consent_source"]);

    // Unchecked permission box -> 422.
    app.post(imports_url(&f, f.main))
        .acting_as(&f.owner)
        .json(json!({
            "preview_token": token,
            "consent_source": "Imported from Buttondown",
            "confirmed": false,
        }))
        .await
        .assert_invalid(&["confirmed"]);

    assert_eq!(
        db::table("newsletter_subscribers")
            .filter(col("publication_id").eq(f.main))
            .count()
            .await?,
        0
    );
    Ok(())
}

#[laravel::test]
async fn member_receives_403_and_non_member_receives_404_on_all_import_endpoints(
    app: Application,
) -> laravel::Result<()> {
    let f = fixture(&app, "CSV Import Auth").await?;
    let outsider = User::factory().create().await?;
    let csv = "email,status\nowner-only@example.test,active\n";

    let preview = upload_preview(&app, &f.owner, preview_url(&f, f.main), csv, "list.csv")
        .await
        .assert_ok()
        .json();
    let token = preview["previewToken"].as_str().expect("token").to_owned();
    let job = app
        .post(imports_url(&f, f.main))
        .acting_as(&f.owner)
        .json(json!({
            "preview_token": token,
            "consent_source": "Owner consent",
            "confirmed": true,
        }))
        .await
        .assert_status(202)
        .json();
    let job_id = job["id"].as_str().expect("job id");

    // Workspace member gets 403 everywhere.
    upload_preview(&app, &f.member, preview_url(&f, f.main), csv, "list.csv")
        .await
        .assert_status(403);
    app.post(imports_url(&f, f.main))
        .acting_as(&f.member)
        .json(json!({
            "preview_token": token,
            "consent_source": "Member attempt",
            "confirmed": true,
        }))
        .await
        .assert_status(403);
    app.get(imports_url(&f, f.main))
        .acting_as(&f.member)
        .await
        .assert_status(403);
    app.get(import_detail_url(&f, f.main, job_id))
        .acting_as(&f.member)
        .await
        .assert_status(403);
    app.get(import_errors_url(&f, f.main, job_id))
        .acting_as(&f.member)
        .await
        .assert_status(403);

    // Non-member gets 404 everywhere.
    upload_preview(&app, &outsider, preview_url(&f, f.main), csv, "list.csv")
        .await
        .assert_not_found();
    app.post(imports_url(&f, f.main))
        .acting_as(&outsider)
        .json(json!({
            "preview_token": token,
            "consent_source": "Outsider attempt",
            "confirmed": true,
        }))
        .await
        .assert_not_found();
    app.get(imports_url(&f, f.main))
        .acting_as(&outsider)
        .await
        .assert_not_found();
    app.get(import_detail_url(&f, f.main, job_id))
        .acting_as(&outsider)
        .await
        .assert_not_found();
    app.get(import_errors_url(&f, f.main, job_id))
        .acting_as(&outsider)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn opt_out_or_global_suppression_between_preview_and_commit_is_skipped(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "CSV Import Race").await?;
    let csv = concat!(
        "email,status\n",
        "optout-between@example.test,active\n",
        "suppressed-between@example.test,active\n",
        "still-eligible@example.test,active\n",
    );

    let preview = upload_preview(&app, &f.owner, preview_url(&f, f.main), csv, "race.csv")
        .await
        .assert_ok()
        .json();
    assert_eq!(preview["counts"]["eligible"], 3);
    let token = preview["previewToken"].as_str().expect("token").to_owned();

    // Between preview and commit:
    // 1. optout-between@example.test opts out in this publication.
    newsletter_support::subscribe(&app, &f.owner, f.workspace, f.main, "optout-between@example.test").await;
    let optout_id = db::table("newsletter_subscribers")
        .filter(col("publication_id").eq(f.main))
        .filter(col("email").eq("optout-between@example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("optout subscriber");
    app.post(format!(
        "/w/{}/newsletters/subscribers/{optout_id}/unsubscribe?publicationId={}",
        f.workspace, f.main
    ))
    .acting_as(&f.owner)
    .header("X-Inertia", "true")
    .form([("", "")])
    .await
    .assert_redirect();

    // 2. suppressed-between@example.test enters newsletter_global_suppressions.
    db::table("newsletter_global_suppressions")
        .insert(values! {
            email: "suppressed-between@example.test",
            reason: "complained",
            created_at: 1_700_000_000_i64,
        })
        .await?;

    // Commit the earlier preview.
    let job = app
        .post(imports_url(&f, f.main))
        .acting_as(&f.owner)
        .json(json!({
            "preview_token": token,
            "consent_source": "Synthetic migration batch",
            "confirmed": true,
        }))
        .await
        .assert_status(202)
        .json();

    assert_eq!(job["status"], "completed");
    assert_eq!(job["counts"]["imported"], 1);
    assert_eq!(job["counts"]["unsubscribed"], 1);
    assert_eq!(job["counts"]["globallySuppressed"], 1);

    // optout-between@example.test must remain unsubscribed.
    assert_eq!(
        db::table("newsletter_subscribers")
            .filter(col("publication_id").eq(f.main))
            .filter(col("email").eq("optout-between@example.test"))
            .value::<String>("status")
            .await?
            .as_deref(),
        Some("unsubscribed")
    );
    // suppressed-between@example.test must never be inserted.
    assert_eq!(
        db::table("newsletter_subscribers")
            .filter(col("publication_id").eq(f.main))
            .filter(col("email").eq("suppressed-between@example.test"))
            .count()
            .await?,
        0
    );
    // still-eligible@example.test was imported.
    assert_eq!(
        db::table("newsletter_subscribers")
            .filter(col("publication_id").eq(f.main))
            .filter(col("email").eq("still-eligible@example.test"))
            .value::<String>("status")
            .await?
            .as_deref(),
        Some("subscribed")
    );

    Ok(())
}

#[laravel::test]
async fn non_sendable_statuses_are_excluded_in_preview_and_final_report(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "CSV Import Statuses").await?;
    let csv = concat!(
        "email,status,tier\n",
        "good-active@example.test,active,free\n",
        "good-subscribed@example.test,subscribed,paid\n",
        "bad-paused@example.test,paused,free\n",
        "bad-pending@example.test,pending,free\n",
        "bad-approval@example.test,needs-approval,free\n",
        "bad-inactive@example.test,inactive,free\n",
        "bad-unknown@example.test,mystery-state,free\n",
    );

    let preview = upload_preview(&app, &f.owner, preview_url(&f, f.main), csv, "statuses.csv")
        .await
        .assert_ok()
        .json();

    assert_eq!(preview["counts"]["total"], 7);
    assert_eq!(preview["counts"]["eligible"], 2);
    assert_eq!(preview["counts"]["nonSendableStatus"], 5);

    let token = preview["previewToken"].as_str().expect("token").to_owned();
    let job = app
        .post(imports_url(&f, f.main))
        .acting_as(&f.owner)
        .json(json!({
            "preview_token": token,
            "consent_source": "Synthetic status test",
            "confirmed": true,
        }))
        .await
        .assert_status(202)
        .json();

    assert_eq!(job["counts"]["imported"], 2);
    assert_eq!(job["counts"]["nonSendableStatus"], 5);
    let errors = job["rowErrors"].as_array().expect("row errors");
    assert_eq!(errors.len(), 5);
    for excluded in [
        "bad-paused@example.test",
        "bad-pending@example.test",
        "bad-approval@example.test",
        "bad-inactive@example.test",
        "bad-unknown@example.test",
    ] {
        assert!(
            errors
                .iter()
                .any(|entry| entry["email"] == excluded && entry["reason"] == "non_sendable_status"),
            "missing non_sendable_status error for {excluded}"
        );
        assert_eq!(
            db::table("newsletter_subscribers")
                .filter(col("publication_id").eq(f.main))
                .filter(col("email").eq(excluded))
                .count()
                .await?,
            0
        );
    }

    Ok(())
}

#[laravel::test]
async fn replaying_same_csv_inserts_zero_duplicates_zero_sequences_and_zero_emails(
    app: Application,
) -> laravel::Result<()> {
    let f = fixture(&app, "CSV Import Replay").await?;
    let mail = laravel::mail::fake();

    // Create and activate a welcome sequence to verify CSV import never triggers it.
    app.post(format!(
        "/w/{}/newsletters/templates?publicationId={}",
        f.workspace, f.main
    ))
    .acting_as(&f.owner)
    .header("X-Inertia", "true")
    .form([
        ("name", "Welcome"),
        ("subject", "Welcome aboard"),
        ("body", "Hello from our newsletter."),
    ])
    .await
    .assert_redirect();
    let template_id = db::table("newsletter_templates")
        .filter(col("publication_id").eq(f.main))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("template")
        .to_string();
    app.post(format!(
        "/w/{}/newsletters/sequences?publicationId={}",
        f.workspace, f.main
    ))
    .acting_as(&f.owner)
    .header("X-Inertia", "true")
    .form([
        ("name", "Welcome series"),
        ("steps[0][kind]", "email"),
        ("steps[0][template_id]", &template_id),
        ("steps[0][delay_days]", "0"),
    ])
    .await
    .assert_redirect();
    let sequence_id = db::table("newsletter_sequences")
        .filter(col("publication_id").eq(f.main))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("sequence");
    app.post(format!(
        "/w/{}/newsletters/sequences/{sequence_id}/status?publicationId={}",
        f.workspace, f.main
    ))
    .acting_as(&f.owner)
    .header("X-Inertia", "true")
    .form([("status", "active")])
    .await
    .assert_redirect();

    let csv = "email,status\nreplay-one@example.test,active\nreplay-two@example.test,subscribed\n";

    // First import.
    let first_preview = upload_preview(&app, &f.owner, preview_url(&f, f.main), csv, "replay.csv")
        .await
        .assert_ok()
        .json();
    let first_token = first_preview["previewToken"].as_str().expect("token").to_owned();
    let first_job = app
        .post(imports_url(&f, f.main))
        .acting_as(&f.owner)
        .json(json!({
            "preview_token": first_token,
            "consent_source": "Initial synthetic import",
            "confirmed": true,
        }))
        .await
        .assert_status(202)
        .json();
    assert_eq!(first_job["counts"]["imported"], 2);

    // Replay the exact same CSV.
    let replay_preview = upload_preview(&app, &f.owner, preview_url(&f, f.main), csv, "replay.csv")
        .await
        .assert_ok()
        .json();
    assert_eq!(replay_preview["counts"]["eligible"], 0);
    assert_eq!(replay_preview["counts"]["existingSubscriber"], 2);
    let replay_token = replay_preview["previewToken"].as_str().expect("token").to_owned();
    let replay_job = app
        .post(imports_url(&f, f.main))
        .acting_as(&f.owner)
        .json(json!({
            "preview_token": replay_token,
            "consent_source": "Replayed synthetic import",
            "confirmed": true,
        }))
        .await
        .assert_status(202)
        .json();
    assert_eq!(replay_job["status"], "completed");
    assert_eq!(replay_job["counts"]["imported"], 0);
    assert_eq!(replay_job["counts"]["existingSubscriber"], 2);

    assert_eq!(
        db::table("newsletter_subscribers")
            .filter(col("publication_id").eq(f.main))
            .count()
            .await?,
        2
    );
    assert_eq!(db::table("newsletter_sequence_runs").count().await?, 0);
    mail.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn preview_token_is_scoped_to_publication_and_cannot_be_reused(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "CSV Import Scope").await?;
    let csv = "email,status\nscoped@example.test,active\n";
    let preview = upload_preview(&app, &f.owner, preview_url(&f, f.main), csv, "scoped.csv")
        .await
        .assert_ok()
        .json();
    let token = preview["previewToken"].as_str().expect("token").to_owned();

    // Committing main publication's preview token against second publication must fail with 422.
    app.post(imports_url(&f, f.second))
        .acting_as(&f.owner)
        .json(json!({
            "preview_token": token,
            "consent_source": "Cross-publication attempt",
            "confirmed": true,
        }))
        .await
        .assert_invalid(&["preview_token"]);

    // Committing to the right publication succeeds once, then reusing the same token returns 409.
    app.post(imports_url(&f, f.main))
        .acting_as(&f.owner)
        .json(json!({
            "preview_token": token,
            "consent_source": "Valid main publication import",
            "confirmed": true,
        }))
        .await
        .assert_status(202);
    app.post(imports_url(&f, f.main))
        .acting_as(&f.owner)
        .json(json!({
            "preview_token": token,
            "consent_source": "Duplicate commit attempt",
            "confirmed": true,
        }))
        .await
        .assert_status(409);

    Ok(())
}

async fn refused(prepare: &'static str) -> String {
    refused_rollback(FORGET_LATER, ROLLBACK, prepare).await
}

#[laravel::test]
async fn rollback_drops_table_while_no_import_is_committed_and_reapplies(app: Application) -> laravel::Result<()> {
    let _f = fixture(&app, "CSV Import Rollback").await?;
    let outcome = db::transaction(async move |tx| {
        tx.query(FORGET_LATER).statement().await?;
        tx.query(ROLLBACK).statement().await?;
        let tables = tx
            .query("SELECT count(*) FROM information_schema.tables WHERE table_name='newsletter_subscriber_imports'")
            .scalar::<i64>()
            .await?;
        assert_eq!(tables, Some(0), "table dropped");
        let recorded = tx
            .query("SELECT count(*) FROM migrations WHERE migration=$1")
            .bind(MIGRATION)
            .scalar::<i64>()
            .await?;
        assert_eq!(recorded, Some(0), "migration row removed so next deploy reapplies it");

        subscriber_imports_migration::migrate(tx).await?;
        let reapplied = tx
            .query("SELECT count(*) FROM information_schema.tables WHERE table_name='newsletter_subscriber_imports'")
            .scalar::<i64>()
            .await?;
        assert_eq!(reapplied, Some(1), "table recreated on reapply");
        Err::<(), _>(laravel::Error::msg("abandon the rollback"))
    })
    .await;
    let error = outcome.expect_err("abandoned").to_string();
    assert!(error.contains("abandon the rollback"), "{error}");
    Ok(())
}

#[laravel::test]
async fn rollback_refuses_once_an_import_is_committed_or_when_later_migration_exists(
    app: Application,
) -> laravel::Result<()> {
    let f = fixture(&app, "CSV Import Rollback Refusal").await?;
    let csv = "email,status\nrollback-guard@example.test,active\n";
    let preview = upload_preview(&app, &f.owner, preview_url(&f, f.main), csv, "guard.csv")
        .await
        .assert_ok()
        .json();
    let token = preview["previewToken"].as_str().expect("token").to_owned();
    app.post(imports_url(&f, f.main))
        .acting_as(&f.owner)
        .json(json!({
            "preview_token": token,
            "consent_source": "Committed batch",
            "confirmed": true,
        }))
        .await
        .assert_status(202);

    let message = refused("").await;
    assert!(
        message.contains("some subscriber imports have been committed"),
        "{message}"
    );
    let message = refused("INSERT INTO migrations(migration,batch) VALUES('2099_01_01_000000_later_step',999)").await;
    assert!(message.contains("a later migration is recorded"), "{message}");
    let message =
        refused("DELETE FROM migrations WHERE migration='2026_12_31_010000_newsletter_subscriber_imports'").await;
    assert!(message.contains("not recorded as applied"), "{message}");
    Ok(())
}

#[laravel::test]
async fn listings_carry_the_first_hundred_row_errors_and_the_csv_carries_all_of_them_as_text(
    app: Application,
) -> laravel::Result<()> {
    let f = fixture(&app, "CSV Import Error Bounds").await?;
    let mut csv = String::from("email,status\n");
    csv.push_str("=2+5+cmd|' /C calc'!A0,active\n");
    for i in 1..150 {
        csv.push_str(&format!("not-an-email-{i},active\n"));
    }
    csv.push_str("valid@example.test,active\n");

    let preview = upload_preview(&app, &f.owner, preview_url(&f, f.main), &csv, "errors.csv")
        .await
        .assert_ok()
        .json();
    assert_eq!(preview["counts"]["invalidEmail"], 150);
    let token = preview["previewToken"].as_str().expect("token").to_owned();
    let job = app
        .post(imports_url(&f, f.main))
        .acting_as(&f.owner)
        .json(json!({
            "preview_token": token,
            "consent_source": "Synthetic error bounds test",
            "confirmed": true,
        }))
        .await
        .assert_status(202)
        .json();
    let job_id = job["id"].as_str().expect("job id").to_owned();

    let listed = app
        .get(imports_url(&f, f.main))
        .acting_as(&f.owner)
        .await
        .assert_ok()
        .json();
    let listed = &listed["imports"][0];
    assert_eq!(listed["id"], job_id.as_str());
    assert_eq!(listed["rowErrorCount"], 150);
    assert_eq!(listed["rowErrors"].as_array().expect("row errors").len(), 100);

    let shown = app
        .get(import_detail_url(&f, f.main, &job_id))
        .acting_as(&f.owner)
        .await
        .assert_ok()
        .json();
    assert_eq!(shown["rowErrorCount"], 150);
    assert_eq!(shown["rowErrors"].as_array().expect("row errors").len(), 150);

    let body = app
        .get(import_errors_url(&f, f.main, &job_id))
        .acting_as(&f.owner)
        .await
        .assert_ok()
        .text();
    assert_eq!(body.lines().count(), 151, "{body}");
    assert!(body.contains("2,\"'=2+5+cmd|' /C calc'!A0\",invalid_email"), "{body}");
    Ok(())
}

async fn row_errors_of(id: uuid::Uuid) -> laravel::Result<Option<i32>> {
    db::transaction(async move |tx| {
        tx.query("SELECT jsonb_array_length(row_errors) FROM newsletter_subscriber_imports WHERE id=$1")
            .bind(id)
            .scalar::<i32>()
            .await
    })
    .await
}

#[laravel::test]
async fn a_new_preview_retires_the_previous_one_and_its_row_errors(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "CSV Import One Preview").await?;
    let csv = "email,status\nfirst@example.test,active\nnot-an-email,active\n";
    let first = upload_preview(&app, &f.owner, preview_url(&f, f.main), csv, "first.csv")
        .await
        .assert_ok()
        .json();
    let first_id: uuid::Uuid = serde_json::from_value(first["importId"].clone())?;
    assert_eq!(row_errors_of(first_id).await?, Some(1));

    upload_preview(&app, &f.owner, preview_url(&f, f.main), csv, "second.csv")
        .await
        .assert_ok();
    app.assert_database_has(
        "newsletter_subscriber_imports",
        json!({"id": first_id, "status": "expired"}),
    )
    .await;
    assert_eq!(row_errors_of(first_id).await?, Some(0));

    app.post(imports_url(&f, f.main))
        .acting_as(&f.owner)
        .json(json!({
            "preview_token": first["previewToken"],
            "consent_source": "Stale preview",
            "confirmed": true,
        }))
        .await
        .assert_status(409);
    Ok(())
}

#[laravel::test]
async fn expired_previews_lose_their_row_errors_when_purged(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "CSV Import Purge Errors").await?;
    let csv = "email,status\nnot-an-email,active\nalso-bad,active\n";
    let preview = upload_preview(&app, &f.owner, preview_url(&f, f.main), csv, "old.csv")
        .await
        .assert_ok()
        .json();
    let id: uuid::Uuid = serde_json::from_value(preview["importId"].clone())?;
    // A preview that expired before purges cleared row errors: payload gone, errors kept.
    db::table("newsletter_subscriber_imports")
        .filter(col("id").eq(id))
        .update(values! { status: "expired" })
        .await?;
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_subscriber_imports SET staged_payload=NULL WHERE id=$1")
            .bind(id)
            .statement()
            .await
    })
    .await?;
    assert_eq!(row_errors_of(id).await?, Some(2));

    app.get(imports_url(&f, f.main)).acting_as(&f.owner).await.assert_ok();
    assert_eq!(
        row_errors_of(id).await?,
        Some(2),
        "polling imports list must remain read-only"
    );

    app.command("newsletters:purge-expired-imports")
        .await
        .assert_successful();
    assert_eq!(row_errors_of(id).await?, Some(0));
    Ok(())
}

#[laravel::test]
async fn list_polling_executes_no_updates_on_subscriber_imports(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "CSV Import ReadOnly Poll").await?;

    // Create one completed import job so the listing returns data.
    let csv = "email,status\npoll-check@example.test,active\n";
    let preview = upload_preview(&app, &f.owner, preview_url(&f, f.main), csv, "poll.csv")
        .await
        .assert_ok()
        .json();
    app.post(imports_url(&f, f.main))
        .acting_as(&f.owner)
        .json(json!({
            "preview_token": preview["previewToken"],
            "consent_source": "Poll check batch",
            "confirmed": true,
        }))
        .await
        .assert_status(202);

    // Also leave an expired preview in the table so any poll-time purge UPDATE would fire.
    let stale_preview = upload_preview(
        &app,
        &f.owner,
        preview_url(&f, f.main),
        "email,status\nstale-bad,active\n",
        "stale.csv",
    )
    .await
    .assert_ok()
    .json();
    let stale_id: uuid::Uuid = serde_json::from_value(stale_preview["importId"].clone())?;
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_subscriber_imports SET preview_expires_at = 0 WHERE id = $1")
            .bind(stale_id)
            .statement()
            .await
    })
    .await?;

    // Guard the table against any UPDATE during GET /subscriber-imports.
    db::transaction(async move |tx| {
        tx.query(
            "CREATE FUNCTION forbid_import_update() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN
               RAISE EXCEPTION 'read-only poll must not update newsletter_subscriber_imports';
             END $$",
        )
        .statement()
        .await?;
        tx.query(
            "CREATE TRIGGER forbid_import_update BEFORE UPDATE ON newsletter_subscriber_imports
             FOR EACH STATEMENT EXECUTE FUNCTION forbid_import_update()",
        )
        .statement()
        .await
    })
    .await?;

    let listed = app
        .get(imports_url(&f, f.main))
        .acting_as(&f.owner)
        .await
        .assert_ok()
        .json();
    assert_eq!(listed["imports"].as_array().expect("imports").len(), 1);
    Ok(())
}

#[laravel::test]
async fn multi_chunk_import_handles_clean_chunks_concurrent_opt_outs_and_suppressions(
    app: Application,
) -> laravel::Result<()> {
    let f = fixture(&app, "CSV Import Multi Chunk").await?;
    let mail = laravel::mail::fake();

    // 250 eligible rows span 3 chunks (100 + 100 + 50): chunks 1 and 3 are completely clean
    // (empty chunk_errors), while chunk 2 encounters a concurrent opt-out, global suppression,
    // and existing subscriber between preview and commit.
    let mut csv = String::from("email,status\n");
    for i in 1..=250 {
        csv.push_str(&format!("chunk-reader-{i:03}@example.test,active\n"));
    }

    let preview = upload_preview(&app, &f.owner, preview_url(&f, f.main), &csv, "multi-chunk.csv")
        .await
        .assert_ok()
        .json();
    assert_eq!(preview["counts"]["total"], 250);
    assert_eq!(preview["counts"]["eligible"], 250);
    let token = preview["previewToken"].as_str().expect("token").to_owned();

    // Concurrent state changes in chunk 2 (rows 101..=200) between preview and commit.
    newsletter_support::subscribe(&app, &f.owner, f.workspace, f.main, "chunk-reader-125@example.test").await;
    let optout_id = db::table("newsletter_subscribers")
        .filter(col("publication_id").eq(f.main))
        .filter(col("email").eq("chunk-reader-125@example.test"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("optout subscriber");
    app.post(format!(
        "/w/{}/newsletters/subscribers/{optout_id}/unsubscribe?publicationId={}",
        f.workspace, f.main
    ))
    .acting_as(&f.owner)
    .header("X-Inertia", "true")
    .form([("", "")])
    .await
    .assert_redirect();

    db::table("newsletter_global_suppressions")
        .insert(values! {
            email: "chunk-reader-150@example.test",
            reason: "complained",
            created_at: 1_700_000_000_i64,
        })
        .await?;

    newsletter_support::subscribe(&app, &f.owner, f.workspace, f.main, "chunk-reader-175@example.test").await;

    let job = app
        .post(imports_url(&f, f.main))
        .acting_as(&f.owner)
        .json(json!({
            "preview_token": token,
            "consent_source": "Multi-chunk synthetic migration",
            "confirmed": true,
        }))
        .await
        .assert_status(202)
        .json();

    assert_eq!(job["status"], "completed");
    assert_eq!(job["counts"]["imported"], 247);
    assert_eq!(job["counts"]["processed"], 250);
    assert_eq!(job["counts"]["unsubscribed"], 1);
    assert_eq!(job["counts"]["globallySuppressed"], 1);
    assert_eq!(job["counts"]["existingSubscriber"], 1);
    assert_eq!(job["rowErrorCount"], 3);

    let errors = job["rowErrors"].as_array().expect("row errors");
    assert_eq!(errors.len(), 3);
    assert_eq!(errors[0]["email"], "chunk-reader-125@example.test");
    assert_eq!(errors[0]["reason"], "unsubscribed");
    assert_eq!(errors[1]["email"], "chunk-reader-150@example.test");
    assert_eq!(errors[1]["reason"], "globally_suppressed");
    assert_eq!(errors[2]["email"], "chunk-reader-175@example.test");
    assert_eq!(errors[2]["reason"], "existing_subscriber");

    assert_eq!(
        db::table("newsletter_subscribers")
            .filter(col("publication_id").eq(f.main))
            .filter(col("status").eq("subscribed"))
            .count()
            .await?,
        248
    );
    assert_eq!(
        db::table("newsletter_subscribers")
            .filter(col("publication_id").eq(f.main))
            .filter(col("email").eq("chunk-reader-125@example.test"))
            .value::<String>("status")
            .await?
            .as_deref(),
        Some("unsubscribed")
    );
    assert_eq!(
        db::table("newsletter_subscribers")
            .filter(col("publication_id").eq(f.main))
            .filter(col("email").eq("chunk-reader-150@example.test"))
            .count()
            .await?,
        0
    );

    mail.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn a_failed_chunk_inserts_nothing_and_leaves_the_import_counters(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "CSV Import Failed Chunk").await?;
    // One chunk holds both rows; inserting the second raises, so the whole chunk must roll back.
    db::transaction(async move |tx| {
        tx.query(
            "CREATE FUNCTION fail_import_insert() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN
               IF NEW.email = 'boom@example.test' THEN RAISE EXCEPTION 'synthetic chunk failure'; END IF;
               RETURN NEW;
             END $$",
        )
        .statement()
        .await?;
        tx.query(
            "CREATE TRIGGER fail_import_insert BEFORE INSERT ON newsletter_subscribers
             FOR EACH ROW EXECUTE FUNCTION fail_import_insert()",
        )
        .statement()
        .await
    })
    .await?;

    let csv = "email,status\ngood@example.test,active\nboom@example.test,active\nnot-an-email,active\n";
    let preview = upload_preview(&app, &f.owner, preview_url(&f, f.main), csv, "failing.csv")
        .await
        .assert_ok()
        .json();
    let id: uuid::Uuid = serde_json::from_value(preview["importId"].clone())?;
    let commit = app
        .post(imports_url(&f, f.main))
        .acting_as(&f.owner)
        .json(json!({
            "preview_token": preview["previewToken"],
            "consent_source": "Synthetic failing chunk",
            "confirmed": true,
        }))
        .await;
    assert!(commit.status().as_u16() >= 202, "{}", commit.status());

    assert_eq!(
        db::table("newsletter_subscribers")
            .filter(col("publication_id").eq(f.main))
            .count()
            .await?,
        0,
        "a failed chunk inserts no subscriber"
    );
    let counters = db::transaction(async move |tx| {
        tx.query(
            "SELECT imported_rows + existing_rows + unsubscribed_rows + suppressed_rows + processed_rows
             FROM newsletter_subscriber_imports WHERE id=$1",
        )
        .bind(id)
        .scalar::<i32>()
        .await
    })
    .await?;
    assert_eq!(counters, Some(0), "a failed chunk counts nothing");
    assert_eq!(
        row_errors_of(id).await?,
        Some(1),
        "only the preview's own error remains"
    );
    let status = db::table("newsletter_subscriber_imports")
        .filter(col("id").eq(id))
        .value::<String>("status")
        .await?;
    assert_ne!(
        status.as_deref(),
        Some("completed"),
        "the failing chunk stopped the import"
    );
    Ok(())
}
