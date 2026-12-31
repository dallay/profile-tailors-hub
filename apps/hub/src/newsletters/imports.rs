//! Owner-only two-step CSV subscriber import (`docs/evidence/newsletter-core-sdd.md`, decision D9).
//!
//! Step 1 (`preview`): parses and bounds an uploaded CSV, maps `email` and optional `status`
//! columns, normalizes addresses, classifies every row against current publication subscribers and
//! global suppressions, stages eligible rows temporarily, and returns a sealed preview token.
//!
//! Step 2 (`commit`): verifies the sealed preview token for the same owner and publication,
//! requires an explicit batch consent statement (1..=500 chars) and permission checkbox, queues a
//! durable background workflow (`RunNewsletterSubscriberImport`), and processes eligible rows in
//! bounded chunks under per-address advisory locks while rechecking unsubscribe/suppression state.
//! Imported rows never trigger welcome sequences and send zero emails.

use std::collections::{HashMap, HashSet};

use laravel::{
    db::{self, FromRow, Transaction},
    validation::{InvalidInput, Validate},
};
use serde::{Deserialize, Serialize};

use crate::workflows::newsletter_subscriber_import::RunNewsletterSubscriberImport;

use super::{Changed, Email, authorize_owner, lock_addresses, publications};

pub(crate) const MAX_CSV_BYTES: usize = 2 * 1024 * 1024;
pub(crate) const MAX_CSV_ROWS: usize = 5_000;
pub(crate) const CHUNK_SIZE: usize = 100;
const PREVIEW_SECONDS: i64 = 3_600;
const PURPOSE: &str = "newsletter-csv-import-preview";

const EMAIL_HEADER_CANDIDATES: &[&str] = &["email", "email_address", "email address", "e-mail", "e_mail", "address"];
const STATUS_HEADER_CANDIDATES: &[&str] = &[
    "status",
    "subscription_status",
    "subscription status",
    "subscriber_status",
    "state",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RowError {
    pub row: usize,
    pub email: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct StagedRow {
    pub row: usize,
    pub email: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ImportCounts {
    pub total: i32,
    pub eligible: i32,
    pub imported: i32,
    pub duplicate_in_file: i32,
    pub existing_subscriber: i32,
    pub unsubscribed: i32,
    pub globally_suppressed: i32,
    pub non_sendable_status: i32,
    pub invalid_email: i32,
    pub processed: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ImportPreview {
    pub import_id: uuid::Uuid,
    pub preview_token: String,
    pub file_name: String,
    pub headers: Vec<String>,
    pub email_column: String,
    pub status_column: Option<String>,
    pub counts: ImportCounts,
    pub row_errors: Vec<RowError>,
    pub expires_at: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ImportJob {
    pub id: uuid::Uuid,
    pub status: String,
    pub file_name: String,
    pub email_column: String,
    pub status_column: Option<String>,
    pub consent_source: Option<String>,
    pub counts: ImportCounts,
    /// Every error in `show`; the first 100 in a listing (see `JOB_LIST_SQL`).
    pub row_errors: Vec<RowError>,
    pub row_error_count: i32,
    pub created_at: i64,
    pub started_at: Option<i64>,
    pub finished_at: Option<i64>,
}

#[derive(FromRow)]
struct ImportJobRow {
    id: uuid::Uuid,
    status: String,
    file_name: String,
    email_column: String,
    status_column: Option<String>,
    consent_source: Option<String>,
    total_rows: i32,
    eligible_rows: i32,
    imported_rows: i32,
    duplicate_rows: i32,
    existing_rows: i32,
    unsubscribed_rows: i32,
    suppressed_rows: i32,
    non_sendable_rows: i32,
    invalid_rows: i32,
    processed_rows: i32,
    row_errors: String,
    row_error_count: i32,
    created_at: i64,
    started_at: Option<i64>,
    finished_at: Option<i64>,
}

impl ImportJobRow {
    fn into_job(self) -> ImportJob {
        let row_errors = serde_json::from_str::<Vec<RowError>>(&self.row_errors).unwrap_or_default();
        ImportJob {
            id: self.id,
            status: self.status,
            file_name: self.file_name,
            email_column: self.email_column,
            status_column: self.status_column,
            consent_source: self.consent_source,
            counts: ImportCounts {
                total: self.total_rows,
                eligible: self.eligible_rows,
                imported: self.imported_rows,
                duplicate_in_file: self.duplicate_rows,
                existing_subscriber: self.existing_rows,
                unsubscribed: self.unsubscribed_rows,
                globally_suppressed: self.suppressed_rows,
                non_sendable_status: self.non_sendable_rows,
                invalid_email: self.invalid_rows,
                processed: self.processed_rows,
            },
            row_errors,
            row_error_count: self.row_error_count,
            created_at: self.created_at,
            started_at: self.started_at,
            finished_at: self.finished_at,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct PreviewSeal {
    purpose: String,
    import_id: uuid::Uuid,
    owner: uuid::Uuid,
    workspace: uuid::Uuid,
    publication: uuid::Uuid,
    eligible_rows: i32,
    issued_at: i64,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct WorkflowBatch {
    pub workspace_id: uuid::Uuid,
    pub publication_id: uuid::Uuid,
    pub consent_source: String,
    pub runnable: bool,
    pub staged_rows: Vec<StagedRow>,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct CommitInput {
    pub preview_token: String,
    pub consent_source: String,
    pub confirmed: bool,
}

/// A listing carries each job's first 100 errors, as many as the page renders, plus their exact
/// count; the full list is one download away. A job holds up to [`MAX_CSV_ROWS`] errors, so
/// listing them all would put megabytes into every newsletters page load.
const JOB_LIST_SQL: &str = "SELECT id, status, file_name, email_column, status_column, consent_source,
    total_rows, eligible_rows, imported_rows, duplicate_rows, existing_rows, unsubscribed_rows,
    suppressed_rows, non_sendable_rows, invalid_rows, processed_rows,
    jsonb_path_query_array(row_errors, '$[0 to 99]')::text AS row_errors,
    jsonb_array_length(row_errors) AS row_error_count, created_at, started_at, finished_at
    FROM newsletter_subscriber_imports
    WHERE publication_id=$1 AND status NOT IN ('previewed','expired')
    ORDER BY created_at DESC, id DESC LIMIT 20";

const JOB_SHOW_SQL: &str = "SELECT id, status, file_name, email_column, status_column, consent_source,
    total_rows, eligible_rows, imported_rows, duplicate_rows, existing_rows, unsubscribed_rows,
    suppressed_rows, non_sendable_rows, invalid_rows, processed_rows,
    row_errors::text AS row_errors, jsonb_array_length(row_errors) AS row_error_count,
    created_at, started_at, finished_at
    FROM newsletter_subscriber_imports
    WHERE id=$1 AND workspace_id=$2 AND publication_id=$3";

pub(crate) async fn list_for_publication(
    tx: &mut Transaction<'_>,
    publication: uuid::Uuid,
) -> laravel::Result<Vec<ImportJob>> {
    let rows = tx
        .query(JOB_LIST_SQL)
        .bind(publication)
        .select_as::<ImportJobRow>()
        .await?;
    Ok(rows.into_iter().map(ImportJobRow::into_job).collect())
}

pub(crate) async fn list(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
) -> laravel::Result<Vec<ImportJob>> {
    db::transaction(async move |tx| {
        authorize_owner(tx, workspace, user).await?;
        let publication = publications::resolve(tx, workspace, publication_id).await?;
        list_for_publication(tx, publication.id).await
    })
    .await
}

pub(crate) async fn show(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
    import_id: uuid::Uuid,
) -> laravel::Result<ImportJob> {
    db::transaction(async move |tx| {
        authorize_owner(tx, workspace, user).await?;
        let publication = publications::resolve(tx, workspace, publication_id).await?;
        let row = tx
            .query(JOB_SHOW_SQL)
            .bind(import_id)
            .bind(workspace)
            .bind(publication.id)
            .select_as::<ImportJobRow>()
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| laravel::abort(404))?;
        Ok(row.into_job())
    })
    .await
}

pub(crate) async fn errors_csv(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
    import_id: uuid::Uuid,
) -> laravel::Result<String> {
    let job = show(workspace, user, publication_id, import_id).await?;
    let mut output = String::from("row,email,reason\n");
    for error in &job.row_errors {
        output.push_str(&error.row.to_string());
        output.push(',');
        push_csv_field(&mut output, &error.email);
        output.push(',');
        push_csv_field(&mut output, &error.reason);
        output.push('\n');
    }
    Ok(output)
}

pub(crate) async fn preview(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
    file_name: String,
    bytes: Vec<u8>,
    email_column: Option<String>,
    status_column: Option<String>,
) -> laravel::Result<ImportPreview> {
    // Check authorization before validating file content so non-members always receive 404 and
    // non-owners always receive 403 even on malformed requests.
    let publication = db::transaction(async move |tx| {
        authorize_owner(tx, workspace, user).await?;
        publications::resolve(tx, workspace, publication_id).await
    })
    .await?;

    if bytes.is_empty() {
        return Err(InvalidInput::new().with("file", "The CSV file is empty.").into());
    }
    if bytes.len() > MAX_CSV_BYTES {
        return Err(InvalidInput::new()
            .with("file", "The CSV file exceeds the 2 MB size limit.")
            .into());
    }
    let text = String::from_utf8(bytes)
        .map_err(|_| laravel::Error::from(InvalidInput::new().with("file", "The CSV file must be valid UTF-8.")))?;

    let rows = parse_csv(&text).map_err(|message| laravel::Error::from(InvalidInput::new().with("file", message)))?;
    let Some((raw_headers, data_rows)) = rows.split_first() else {
        return Err(InvalidInput::new()
            .with(
                "file",
                "The CSV file must contain a header row and at least one data row.",
            )
            .into());
    };
    let headers: Vec<String> = raw_headers.iter().map(|h| h.trim().to_owned()).collect();
    if headers.is_empty() || headers.iter().all(|h| h.is_empty()) {
        return Err(InvalidInput::new()
            .with("file", "The CSV file must contain column headers.")
            .into());
    }
    if data_rows.is_empty() {
        return Err(InvalidInput::new()
            .with("file", "The CSV file contains no subscriber rows.")
            .into());
    }
    if data_rows.len() > MAX_CSV_ROWS {
        return Err(InvalidInput::new()
            .with(
                "file",
                format!("The CSV file exceeds the maximum of {MAX_CSV_ROWS} rows per import."),
            )
            .into());
    }

    let (email_idx, resolved_email_col) = resolve_email_column(&headers, email_column.as_deref())?;
    let resolved_status = resolve_status_column(&headers, status_column.as_deref())?;
    let status_idx = resolved_status.as_ref().map(|(idx, _)| *idx);
    let resolved_status_col = resolved_status.map(|(_, name)| name);

    // Pre-validate emails so we can batch-query DB state in two queries.
    let mut parsed_rows: Vec<(usize, String, Option<String>, Option<String>)> = Vec::with_capacity(data_rows.len());
    let mut unique_valid_emails: Vec<String> = Vec::new();
    let mut seen_for_query: HashSet<String> = HashSet::new();

    for (index, record) in data_rows.iter().enumerate() {
        let row_num = index + 2;
        let raw_email = record.get(email_idx).map(String::as_str).unwrap_or("");
        let normalized = raw_email.trim().to_ascii_lowercase();
        let valid = !normalized.is_empty()
            && (Email {
                email: normalized.clone(),
            })
            .validate()
            .await
            .is_ok();
        let raw_status = status_idx.map(|idx| record.get(idx).map(String::as_str).unwrap_or("").trim().to_owned());
        if valid {
            if seen_for_query.insert(normalized.clone()) {
                unique_valid_emails.push(normalized.clone());
            }
            parsed_rows.push((row_num, raw_email.trim().to_owned(), Some(normalized), raw_status));
        } else {
            parsed_rows.push((row_num, raw_email.trim().to_owned(), None, raw_status));
        }
    }

    let safe_file_name: String = file_name.trim().chars().filter(|c| !c.is_control()).take(255).collect();
    let safe_file_name = if safe_file_name.is_empty() {
        "subscribers.csv".to_owned()
    } else {
        safe_file_name
    };

    let pub_id = publication.id;
    db::transaction(async move |tx| {
        authorize_owner(tx, workspace, user).await?;
        purge_expired_for_publication(tx, pub_id).await?;
        // One live preview per publication: a new one retires the others, so an owner cannot pile
        // up staged rows and row errors, and an older token answers 409 like any stale preview.
        // `authorize_owner` above locks the workspace row FOR UPDATE, so concurrent previews of
        // the same workspace run this retirement and their insert one after another.
        tx.query(
            "UPDATE newsletter_subscriber_imports
             SET status='expired', staged_payload=NULL, row_errors='[]'::jsonb
             WHERE publication_id=$1 AND status='previewed'",
        )
        .bind(pub_id)
        .statement()
        .await?;

        let (suppressed_set, existing_map) = load_existing_states(tx, pub_id, &unique_valid_emails).await?;

        let mut seen_emails: HashSet<String> = HashSet::new();
        let mut counts = ImportCounts {
            total: i32::try_from(parsed_rows.len()).map_err(|_| laravel::abort(422))?,
            ..ImportCounts::default()
        };
        let mut staged_rows: Vec<StagedRow> = Vec::new();
        let mut row_errors: Vec<RowError> = Vec::new();

        for (row_num, raw_email, valid_email, raw_status) in parsed_rows {
            let Some(email) = valid_email else {
                counts.invalid_email += 1;
                row_errors.push(RowError {
                    row: row_num,
                    email: raw_email.chars().take(254).collect(),
                    reason: "invalid_email".to_owned(),
                });
                continue;
            };

            if !seen_emails.insert(email.clone()) {
                counts.duplicate_in_file += 1;
                row_errors.push(RowError {
                    row: row_num,
                    email,
                    reason: "duplicate_in_file".to_owned(),
                });
                continue;
            }

            if suppressed_set.contains(&email) {
                counts.globally_suppressed += 1;
                row_errors.push(RowError {
                    row: row_num,
                    email,
                    reason: "globally_suppressed".to_owned(),
                });
                continue;
            }

            if let Some(existing_status) = existing_map.get(&email) {
                if existing_status == "unsubscribed" {
                    counts.unsubscribed += 1;
                    row_errors.push(RowError {
                        row: row_num,
                        email,
                        reason: "unsubscribed".to_owned(),
                    });
                } else {
                    counts.existing_subscriber += 1;
                    row_errors.push(RowError {
                        row: row_num,
                        email,
                        reason: "existing_subscriber".to_owned(),
                    });
                }
                continue;
            }

            if let Some(status_value) = raw_status.as_deref()
                && !is_sendable_csv_status(status_value)
            {
                counts.non_sendable_status += 1;
                row_errors.push(RowError {
                    row: row_num,
                    email,
                    reason: "non_sendable_status".to_owned(),
                });
                continue;
            }

            counts.eligible += 1;
            staged_rows.push(StagedRow { row: row_num, email });
        }

        let now = laravel::now().timestamp().as_second();
        let expires_at = now + PREVIEW_SECONDS;
        let staged_json = serde_json::to_string(&staged_rows).map_err(|_| laravel::abort(500))?;
        let errors_json = serde_json::to_string(&row_errors).map_err(|_| laravel::abort(500))?;

        let import_id = tx
            .query(
                "INSERT INTO newsletter_subscriber_imports(
                    workspace_id, publication_id, created_by, status, file_name,
                    email_column, status_column, total_rows, eligible_rows,
                    duplicate_rows, existing_rows, unsubscribed_rows, suppressed_rows,
                    non_sendable_rows, invalid_rows, staged_payload, row_errors,
                    preview_expires_at, created_at
                ) VALUES($1,$2,$3,'previewed',$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15::jsonb,$16::jsonb,$17,$18)
                RETURNING id",
            )
            .bind(workspace)
            .bind(pub_id)
            .bind(user)
            .bind(&safe_file_name)
            .bind(&resolved_email_col)
            .bind(resolved_status_col.as_deref())
            .bind(counts.total)
            .bind(counts.eligible)
            .bind(counts.duplicate_in_file)
            .bind(counts.existing_subscriber)
            .bind(counts.unsubscribed)
            .bind(counts.globally_suppressed)
            .bind(counts.non_sendable_status)
            .bind(counts.invalid_email)
            .bind(staged_json)
            .bind(errors_json)
            .bind(expires_at)
            .bind(now)
            .scalar::<uuid::Uuid>()
            .await?
            .ok_or_else(|| laravel::abort(500))?;

        let preview_token = laravel::crypt::encrypt(&PreviewSeal {
            purpose: PURPOSE.to_owned(),
            import_id,
            owner: user,
            workspace,
            publication: pub_id,
            eligible_rows: counts.eligible,
            issued_at: now,
        })?;

        Ok(ImportPreview {
            import_id,
            preview_token,
            file_name: safe_file_name,
            headers,
            email_column: resolved_email_col,
            status_column: resolved_status_col,
            counts,
            row_errors,
            expires_at,
        })
    })
    .await
}

pub(crate) async fn commit(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
    input: CommitInput,
) -> laravel::Result<ImportJob> {
    let source = input.consent_source.trim().to_owned();
    let confirmed = input.confirmed;
    let preview_token = input.preview_token.trim().to_owned();

    let (pub_id, import_id) = db::transaction(async move |tx| {
        authorize_owner(tx, workspace, user).await?;
        let publication = publications::resolve(tx, workspace, publication_id).await?;
        purge_expired_for_publication(tx, publication.id).await?;

        let mut errors = InvalidInput::new();
        if source.is_empty() || source.chars().count() > 500 {
            errors = errors.with(
                "consent_source",
                "Enter a consent statement between 1 and 500 characters.",
            );
        }
        if !confirmed {
            errors = errors.with(
                "confirmed",
                "Confirm that you have permission to email these subscribers.",
            );
        }
        if !errors.is_empty() {
            return Err(errors.into());
        }

        let seal: PreviewSeal = laravel::crypt::decrypt(&preview_token).map_err(|_| {
            laravel::Error::from(
                InvalidInput::new().with("preview_token", "Run a CSV preview before confirming the import."),
            )
        })?;
        if seal.purpose != PURPOSE
            || seal.owner != user
            || seal.workspace != workspace
            || seal.publication != publication.id
        {
            return Err(InvalidInput::new()
                .with(
                    "preview_token",
                    "This preview does not match the active publication or owner.",
                )
                .into());
        }

        let now = laravel::now().timestamp().as_second();
        let age = now - seal.issued_at;
        if !(0..=PREVIEW_SECONDS).contains(&age) {
            return Err(laravel::abort(409));
        }

        let row = tx
            .query(
                "SELECT status, preview_expires_at, staged_payload IS NOT NULL AS has_payload
                 FROM newsletter_subscriber_imports
                 WHERE id=$1 AND workspace_id=$2 AND publication_id=$3 AND created_by=$4
                 FOR UPDATE",
            )
            .bind(seal.import_id)
            .bind(workspace)
            .bind(publication.id)
            .bind(user)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        let status: String = row.try_get("status")?;
        let preview_expires_at: i64 = row.try_get("preview_expires_at")?;
        let has_payload: bool = row.try_get("has_payload")?;
        if status != "previewed" {
            return Err(laravel::abort(409));
        }
        if !has_payload || preview_expires_at < now {
            tx.query(
                "UPDATE newsletter_subscriber_imports
                 SET status='expired', staged_payload=NULL, row_errors='[]'::jsonb WHERE id=$1",
            )
            .bind(seal.import_id)
            .statement()
            .await?;
            return Err(laravel::abort(409));
        }

        tx.query(
            "UPDATE newsletter_subscriber_imports
             SET status='queued', consent_source=$1, permission_confirmed=TRUE
             WHERE id=$2",
        )
        .bind(&source)
        .bind(seal.import_id)
        .statement()
        .await?;

        crate::outbox::enqueue(
            tx,
            &Changed {
                workspace_id: workspace,
                action: "subscriber_import_queued",
            },
        )
        .await?;

        Ok((publication.id, seal.import_id))
    })
    .await?;

    let started = RunNewsletterSubscriberImport { import_id }
        .start()
        .unique(format!("newsletter-subscriber-import:{import_id}"))
        .await?;

    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_subscriber_imports SET workflow_run_id=$1 WHERE id=$2")
            .bind(started.id())
            .bind(import_id)
            .statement()
            .await?;
        let row = tx
            .query(JOB_SHOW_SQL)
            .bind(import_id)
            .bind(workspace)
            .bind(pub_id)
            .select_as::<ImportJobRow>()
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| laravel::abort(404))?;
        Ok(row.into_job())
    })
    .await
}

pub(crate) async fn load_workflow_batch(import_id: uuid::Uuid) -> laravel::Result<WorkflowBatch> {
    db::transaction(async move |tx| {
        let row = tx
            .query(
                "SELECT i.workspace_id, i.publication_id, i.status, i.consent_source,
                        i.staged_payload::text AS staged_payload, w.archived_at
                 FROM newsletter_subscriber_imports i
                 JOIN workspaces w ON w.id = i.workspace_id
                 WHERE i.id = $1",
            )
            .bind(import_id)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        let workspace_id: uuid::Uuid = row.try_get("workspace_id")?;
        let publication_id: uuid::Uuid = row.try_get("publication_id")?;
        let status: String = row.try_get("status")?;
        let consent_source: Option<String> = row.try_get("consent_source")?;
        let staged_payload: Option<String> = row.try_get("staged_payload")?;
        let archived_at: Option<i64> = row.try_get("archived_at")?;

        let runnable =
            matches!(status.as_str(), "queued" | "running") && archived_at.is_none() && consent_source.is_some();
        let staged_rows = staged_payload
            .as_deref()
            .and_then(|json| serde_json::from_str::<Vec<StagedRow>>(json).ok())
            .unwrap_or_default();

        Ok(WorkflowBatch {
            workspace_id,
            publication_id,
            consent_source: consent_source.unwrap_or_default(),
            runnable,
            staged_rows,
        })
    })
    .await
}

pub(crate) async fn mark_running(import_id: uuid::Uuid) -> laravel::Result<()> {
    let now = laravel::now().timestamp().as_second();
    db::transaction(async move |tx| {
        tx.query(
            "UPDATE newsletter_subscriber_imports
             SET status='running', started_at=COALESCE(started_at,$1)
             WHERE id=$2 AND status IN ('queued','running')",
        )
        .bind(now)
        .bind(import_id)
        .statement()
        .await?;
        Ok(())
    })
    .await
}

pub(crate) async fn process_chunk(
    import_id: uuid::Uuid,
    workspace_id: uuid::Uuid,
    publication_id: uuid::Uuid,
    consent_source: String,
    chunk: Vec<StagedRow>,
) -> laravel::Result<()> {
    let now = laravel::now().timestamp().as_second();
    db::transaction(async move |tx| {
        let active_workspace = tx
            .query("SELECT 1 FROM workspaces WHERE id=$1 AND archived_at IS NULL")
            .bind(workspace_id)
            .select_one()
            .await?
            .is_some();
        if !active_workspace {
            return Ok(());
        }

        let mut imported: i32 = 0;
        let mut existing: i32 = 0;
        let mut unsubscribed: i32 = 0;
        let mut suppressed: i32 = 0;
        let processed = i32::try_from(chunk.len()).map_err(|_| laravel::abort(500))?;
        let mut chunk_errors: Vec<RowError> = Vec::new();

        // Lock every address of the chunk in one statement, in a fixed order, under the same keys
        // as `lock_address`, then read their state and insert the eligible ones in one batch each:
        // four statements a chunk instead of three per row, with the same recheck under the lock.
        let emails: Vec<String> = chunk.iter().map(|item| item.email.clone()).collect();
        lock_addresses(tx, &emails).await?;
        let (suppressed_set, existing_map) = load_existing_states(tx, publication_id, &emails).await?;

        let mut eligible: Vec<StagedRow> = Vec::new();
        for item in chunk {
            if suppressed_set.contains(&item.email) {
                suppressed += 1;
                chunk_errors.push(RowError {
                    row: item.row,
                    email: item.email,
                    reason: "globally_suppressed".to_owned(),
                });
            } else if let Some(status) = existing_map.get(&item.email) {
                let reason = if status == "unsubscribed" {
                    unsubscribed += 1;
                    "unsubscribed"
                } else {
                    existing += 1;
                    "existing_subscriber"
                };
                chunk_errors.push(RowError {
                    row: item.row,
                    email: item.email,
                    reason: reason.to_owned(),
                });
            } else {
                eligible.push(item);
            }
        }

        if !eligible.is_empty() {
            let eligible_json = serde_json::to_string(&eligible.iter().map(|item| &item.email).collect::<Vec<_>>())
                .map_err(|_| laravel::abort(500))?;
            // Never trigger welcome sequences or send any emails on CSV import.
            let inserted: HashSet<String> = tx
                .query(
                    "INSERT INTO newsletter_subscribers(workspace_id, publication_id, email, consent_source, consented_at, status)
                     SELECT $1, $2, e, $3, $4, 'subscribed' FROM jsonb_array_elements_text($5::jsonb) AS t(e)
                     ON CONFLICT(publication_id, email) DO NOTHING
                     RETURNING email",
                )
                .bind(workspace_id)
                .bind(publication_id)
                .bind(&consent_source)
                .bind(now)
                .bind(&eligible_json)
                .select_as::<String>()
                .await?
                .into_iter()
                .collect();
            for item in eligible {
                if inserted.contains(&item.email) {
                    imported += 1;
                } else {
                    existing += 1;
                    chunk_errors.push(RowError {
                        row: item.row,
                        email: item.email,
                        reason: "existing_subscriber".to_owned(),
                    });
                }
            }
        }
        if chunk_errors.is_empty() {
            tx.query(
                "UPDATE newsletter_subscriber_imports
                 SET imported_rows = imported_rows + $1,
                     existing_rows = existing_rows + $2,
                     unsubscribed_rows = unsubscribed_rows + $3,
                     suppressed_rows = suppressed_rows + $4,
                     processed_rows = processed_rows + $5
                 WHERE id = $6",
            )
            .bind(imported)
            .bind(existing)
            .bind(unsubscribed)
            .bind(suppressed)
            .bind(processed)
            .bind(import_id)
            .statement()
            .await?;
        } else {
            chunk_errors.sort_by_key(|error| error.row);
            let errors_json = serde_json::to_string(&chunk_errors).map_err(|_| laravel::abort(500))?;
            tx.query(
                "UPDATE newsletter_subscriber_imports
                 SET imported_rows = imported_rows + $1,
                     existing_rows = existing_rows + $2,
                     unsubscribed_rows = unsubscribed_rows + $3,
                     suppressed_rows = suppressed_rows + $4,
                     processed_rows = processed_rows + $5,
                     row_errors = row_errors || $6::jsonb
                 WHERE id = $7",
            )
            .bind(imported)
            .bind(existing)
            .bind(unsubscribed)
            .bind(suppressed)
            .bind(processed)
            .bind(errors_json)
            .bind(import_id)
            .statement()
            .await?;
        }

        Ok(())
    })
    .await
}

pub(crate) async fn mark_completed(import_id: uuid::Uuid, workspace_id: uuid::Uuid) -> laravel::Result<()> {
    let now = laravel::now().timestamp().as_second();
    db::transaction(async move |tx| {
        tx.query(
            "UPDATE newsletter_subscriber_imports
             SET status='completed', finished_at=$1, staged_payload=NULL
             WHERE id=$2",
        )
        .bind(now)
        .bind(import_id)
        .statement()
        .await?;
        crate::outbox::enqueue(
            tx,
            &Changed {
                workspace_id,
                action: "subscriber_import_completed",
            },
        )
        .await?;
        Ok(())
    })
    .await
}

pub(crate) async fn mark_failed(import_id: uuid::Uuid) -> laravel::Result<()> {
    let now = laravel::now().timestamp().as_second();
    db::transaction(async move |tx| {
        tx.query(
            "UPDATE newsletter_subscriber_imports
             SET status='failed', finished_at=$1, staged_payload=NULL
             WHERE id=$2 AND status NOT IN ('completed','expired')",
        )
        .bind(now)
        .bind(import_id)
        .statement()
        .await?;
        Ok(())
    })
    .await
}

pub(crate) async fn purge_expired() -> laravel::Result<u64> {
    let now = laravel::now().timestamp().as_second();
    db::transaction(async move |tx| {
        let affected = tx
            .query(
                "UPDATE newsletter_subscriber_imports
                 SET status = CASE WHEN status = 'previewed' THEN 'expired' ELSE status END,
                     staged_payload = NULL,
                     row_errors = CASE WHEN status IN ('previewed', 'expired') THEN '[]'::jsonb
                                       ELSE row_errors END
                 WHERE (staged_payload IS NOT NULL
                        AND ((status = 'previewed' AND preview_expires_at < $1)
                             OR status IN ('completed', 'failed', 'expired')))
                    OR (status = 'expired' AND row_errors <> '[]'::jsonb)",
            )
            .bind(now)
            .statement()
            .await?
            .rows_affected();
        Ok(affected)
    })
    .await
}

async fn purge_expired_for_publication(tx: &mut Transaction<'_>, publication_id: uuid::Uuid) -> laravel::Result<()> {
    let now = laravel::now().timestamp().as_second();
    tx.query(
        "UPDATE newsletter_subscriber_imports
         SET status = CASE WHEN status = 'previewed' THEN 'expired' ELSE status END,
             staged_payload = NULL,
             row_errors = CASE WHEN status IN ('previewed', 'expired') THEN '[]'::jsonb
                               ELSE row_errors END
         WHERE publication_id = $1
           AND ((staged_payload IS NOT NULL
                 AND ((status = 'previewed' AND preview_expires_at < $2)
                      OR status IN ('completed', 'failed', 'expired')))
                OR (status = 'expired' AND row_errors <> '[]'::jsonb))",
    )
    .bind(publication_id)
    .bind(now)
    .statement()
    .await?;
    Ok(())
}

async fn load_existing_states(
    tx: &mut Transaction<'_>,
    publication_id: uuid::Uuid,
    emails: &[String],
) -> laravel::Result<(HashSet<String>, HashMap<String, String>)> {
    if emails.is_empty() {
        return Ok((HashSet::new(), HashMap::new()));
    }
    let emails_json = serde_json::to_string(emails).map_err(|_| laravel::abort(500))?;
    let suppressed_rows = tx
        .query("SELECT email FROM newsletter_global_suppressions WHERE email IN (SELECT jsonb_array_elements_text($1::jsonb))")
        .bind(&emails_json)
        .select_as::<String>()
        .await?;
    let suppressed_set: HashSet<String> = suppressed_rows.into_iter().collect();

    #[derive(FromRow)]
    struct ExistingSubscriber {
        email: String,
        status: String,
    }
    let existing_rows = tx
        .query("SELECT email, status FROM newsletter_subscribers WHERE publication_id=$1 AND email IN (SELECT jsonb_array_elements_text($2::jsonb))")
        .bind(publication_id)
        .bind(&emails_json)
        .select_as::<ExistingSubscriber>()
        .await?;
    let existing_map: HashMap<String, String> = existing_rows.into_iter().map(|row| (row.email, row.status)).collect();

    Ok((suppressed_set, existing_map))
}

fn is_sendable_csv_status(raw: &str) -> bool {
    matches!(raw.trim().to_ascii_lowercase().as_str(), "active" | "subscribed")
}

fn resolve_email_column(headers: &[String], requested: Option<&str>) -> laravel::Result<(usize, String)> {
    if let Some(requested) = requested.map(str::trim).filter(|value| !value.is_empty()) {
        return find_header_index(headers, requested)
            .map(|idx| (idx, headers[idx].clone()))
            .ok_or_else(|| {
                InvalidInput::new()
                    .with("email_column", "Selected email column was not found in the CSV header.")
                    .into()
            });
    }
    for candidate in EMAIL_HEADER_CANDIDATES {
        if let Some(idx) = find_header_index(headers, candidate) {
            return Ok((idx, headers[idx].clone()));
        }
    }
    Err(InvalidInput::new()
        .with(
            "email_column",
            "Could not detect an email column. Map the email column explicitly.",
        )
        .into())
}

fn resolve_status_column(headers: &[String], requested: Option<&str>) -> laravel::Result<Option<(usize, String)>> {
    if let Some(requested) = requested {
        let trimmed = requested.trim();
        if trimmed.is_empty() || trimmed == "__none__" {
            return Ok(None);
        }
        return find_header_index(headers, trimmed)
            .map(|idx| Some((idx, headers[idx].clone())))
            .ok_or_else(|| {
                InvalidInput::new()
                    .with(
                        "status_column",
                        "Selected status column was not found in the CSV header.",
                    )
                    .into()
            });
    }
    for candidate in STATUS_HEADER_CANDIDATES {
        if let Some(idx) = find_header_index(headers, candidate) {
            return Ok(Some((idx, headers[idx].clone())));
        }
    }
    Ok(None)
}

fn find_header_index(headers: &[String], target: &str) -> Option<usize> {
    if let Some(idx) = headers.iter().position(|h| h == target) {
        return Some(idx);
    }
    let lowered = target.to_ascii_lowercase();
    headers.iter().position(|h| h.trim().to_ascii_lowercase() == lowered)
}

fn starts_with_formula_trigger(value: &str) -> bool {
    value.starts_with(['=', '+', '-', '@', '\t', '\r'])
}

/// Writes one CSV field. The email column is raw text from an uploaded file, so a value that a
/// spreadsheet would read as a formula (`=`, `+`, `-`, `@`, tab or CR first, including after
/// leading whitespace) gets a leading `'` and is quoted: it then opens as text, never as a
/// formula or DDE link.
fn push_csv_field(output: &mut String, value: &str) {
    let formula = starts_with_formula_trigger(value) || starts_with_formula_trigger(value.trim_start());
    if formula || value.contains([',', '"', '\n', '\r']) {
        output.push('"');
        if formula {
            output.push('\'');
        }
        for ch in value.chars() {
            if ch == '"' {
                output.push('"');
            }
            output.push(ch);
        }
        output.push('"');
    } else {
        output.push_str(value);
    }
}

/// Minimal RFC 4180 CSV parser supporting quoted fields, escaped quotes (`""`), CRLF/LF line
/// endings, and UTF-8 BOM stripping.
fn parse_csv(input: &str) -> Result<Vec<Vec<String>>, &'static str> {
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut chars = input.chars().peekable();
    let mut in_quotes = false;
    let mut at_field_start = true;

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(ch);
            }
            continue;
        }

        match ch {
            '"' if at_field_start => {
                in_quotes = true;
                at_field_start = false;
            }
            ',' => {
                row.push(std::mem::take(&mut field));
                at_field_start = true;
            }
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                row.push(std::mem::take(&mut field));
                if !row.iter().all(|cell| cell.trim().is_empty()) {
                    rows.push(std::mem::take(&mut row));
                } else {
                    row.clear();
                }
                at_field_start = true;
            }
            '\n' => {
                row.push(std::mem::take(&mut field));
                if !row.iter().all(|cell| cell.trim().is_empty()) {
                    rows.push(std::mem::take(&mut row));
                } else {
                    row.clear();
                }
                at_field_start = true;
            }
            other => {
                field.push(other);
                at_field_start = false;
            }
        }
    }

    if in_quotes {
        return Err("Malformed CSV: unclosed quoted field.");
    }

    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        if !row.iter().all(|cell| cell.trim().is_empty()) {
            rows.push(row);
        }
    }

    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rfc4180_csv_with_quotes_bom_and_crlf() {
        let raw = "\u{feff}email,status,tier\r\n\"Ada@Example.Test\",active,free\r\n\"bad,email\",\"paused\",\"\"\"quoted\"\"\"\r\n\r\n";
        let rows = parse_csv(raw).expect("valid csv");
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0], vec!["email", "status", "tier"]);
        assert_eq!(rows[1], vec!["Ada@Example.Test", "active", "free"]);
        assert_eq!(rows[2], vec!["bad,email", "paused", "\"quoted\""]);
    }

    fn csv_field(value: &str) -> String {
        let mut output = String::new();
        push_csv_field(&mut output, value);
        output
    }

    #[test]
    fn csv_fields_that_spreadsheets_would_evaluate_open_as_text() {
        assert_eq!(csv_field("=2+5+cmd|' /C calc'!A0"), "\"'=2+5+cmd|' /C calc'!A0\"");
        assert_eq!(csv_field("=SUM(1,1)"), "\"'=SUM(1,1)\"");
        assert_eq!(csv_field("+1"), "\"'+1\"");
        assert_eq!(csv_field("+1+1"), "\"'+1+1\"");
        assert_eq!(csv_field("-1"), "\"'-1\"");
        assert_eq!(csv_field("-1+1"), "\"'-1+1\"");
        assert_eq!(csv_field("@SUM(A1)"), "\"'@SUM(A1)\"");
        assert_eq!(csv_field("@SUM(1,1)"), "\"'@SUM(1,1)\"");
        assert_eq!(csv_field("\tx"), "\"'\tx\"");
        assert_eq!(csv_field("\t=1+1"), "\"'\t=1+1\"");
        assert_eq!(csv_field("\rx"), "\"'\rx\"");
        assert_eq!(csv_field(" =1+1"), "\"' =1+1\"");
        assert_eq!(csv_field("  +1+1"), "\"'  +1+1\"");
        assert_eq!(csv_field(" -1+1"), "\"' -1+1\"");
        assert_eq!(csv_field(" @SUM(1,1)"), "\"' @SUM(1,1)\"");
        assert_eq!(csv_field("\n=1+1"), "\"'\n=1+1\"");
        assert_eq!(csv_field("=\"a\",b"), "\"'=\"\"a\"\",b\"");
        assert_eq!(csv_field(" =\"a\",b"), "\"' =\"\"a\"\",b\"");
        assert_eq!(csv_field("reader@example.test"), "reader@example.test");
        assert_eq!(csv_field("a-b@example.test"), "a-b@example.test");
        assert_eq!(csv_field("  reader@example.test"), "  reader@example.test");
        assert_eq!(csv_field("bad,email"), "\"bad,email\"");
        assert_eq!(csv_field(""), "");
        assert_eq!(csv_field("   "), "   ");
    }

    #[test]
    fn rejects_unclosed_quote() {
        let err = parse_csv("email,status\n\"unclosed@example.test,active").unwrap_err();
        assert!(err.contains("unclosed"));
    }

    #[test]
    fn non_sendable_statuses_are_excluded() {
        assert!(is_sendable_csv_status("active"));
        assert!(is_sendable_csv_status(" ACTIVE "));
        assert!(is_sendable_csv_status("subscribed"));
        for status in [
            "paused",
            "pending",
            "needs-approval",
            "needs_approval",
            "inactive",
            "unsubscribed",
            "bounced",
            "unknown-state",
            "",
        ] {
            assert!(!is_sendable_csv_status(status), "{status} must be non-sendable");
        }
    }
}
