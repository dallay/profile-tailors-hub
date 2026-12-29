//! Slice P1-8 of `docs/evidence/newsletter-core-sdd.md` (decision D9): two-step owner-only CSV
//! subscriber import with dry-run preview, batch consent attestation, durable background job
//! execution, and staged payload purging on completion or expiration.
//! Rollback: `database/rollbacks/newsletter_subscriber_imports.sql`.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "CREATE TABLE newsletter_subscriber_imports (
            id UUID PRIMARY KEY DEFAULT uuidv7(),
            workspace_id UUID NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
            publication_id UUID NOT NULL,
            created_by UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            status TEXT NOT NULL DEFAULT 'previewed'
                CHECK (status IN ('previewed','queued','running','completed','failed','expired')),
            file_name VARCHAR(255) NOT NULL,
            email_column VARCHAR(120) NOT NULL,
            status_column VARCHAR(120),
            consent_source VARCHAR(500),
            permission_confirmed BOOLEAN NOT NULL DEFAULT FALSE,
            total_rows INTEGER NOT NULL DEFAULT 0 CHECK (total_rows >= 0),
            eligible_rows INTEGER NOT NULL DEFAULT 0 CHECK (eligible_rows >= 0),
            imported_rows INTEGER NOT NULL DEFAULT 0 CHECK (imported_rows >= 0),
            duplicate_rows INTEGER NOT NULL DEFAULT 0 CHECK (duplicate_rows >= 0),
            existing_rows INTEGER NOT NULL DEFAULT 0 CHECK (existing_rows >= 0),
            unsubscribed_rows INTEGER NOT NULL DEFAULT 0 CHECK (unsubscribed_rows >= 0),
            suppressed_rows INTEGER NOT NULL DEFAULT 0 CHECK (suppressed_rows >= 0),
            non_sendable_rows INTEGER NOT NULL DEFAULT 0 CHECK (non_sendable_rows >= 0),
            invalid_rows INTEGER NOT NULL DEFAULT 0 CHECK (invalid_rows >= 0),
            processed_rows INTEGER NOT NULL DEFAULT 0 CHECK (processed_rows >= 0),
            staged_payload JSONB,
            row_errors JSONB NOT NULL DEFAULT '[]'::jsonb,
            workflow_run_id UUID,
            preview_expires_at BIGINT NOT NULL,
            created_at BIGINT NOT NULL,
            started_at BIGINT,
            finished_at BIGINT,
            CONSTRAINT newsletter_subscriber_imports_publication_workspace_fk
                FOREIGN KEY (publication_id, workspace_id)
                REFERENCES newsletter_publications(id, workspace_id) ON DELETE CASCADE,
            CONSTRAINT newsletter_subscriber_imports_commit_consent CHECK (
                status IN ('previewed', 'expired') OR (
                    consent_source IS NOT NULL
                    AND char_length(consent_source) BETWEEN 1 AND 500
                    AND permission_confirmed = TRUE
                )
            )
        )",
        "CREATE INDEX newsletter_subscriber_imports_publication_created
            ON newsletter_subscriber_imports(publication_id, created_at DESC, id DESC)",
        "CREATE INDEX newsletter_subscriber_imports_preview_expiry
            ON newsletter_subscriber_imports(preview_expires_at)
            WHERE staged_payload IS NOT NULL",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
