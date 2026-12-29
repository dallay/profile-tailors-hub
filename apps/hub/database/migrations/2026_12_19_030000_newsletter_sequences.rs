use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "ALTER TABLE newsletter_subscribers ADD CONSTRAINT newsletter_subscribers_id_publication_unique UNIQUE(id,publication_id)",
        "ALTER TABLE newsletter_campaigns ADD COLUMN is_automation BOOLEAN NOT NULL DEFAULT false",
        "CREATE TABLE newsletter_sequences (
            id BIGSERIAL PRIMARY KEY,
            workspace_id BIGINT NOT NULL,
            publication_id BIGINT NOT NULL,
            name VARCHAR(120) NOT NULL,
            trigger TEXT NOT NULL CHECK(trigger='subscriber_confirmed'),
            status TEXT NOT NULL DEFAULT 'draft' CHECK(status IN ('draft','active','paused')),
            created_at BIGINT NOT NULL,
            updated_at BIGINT NOT NULL,
            activated_at BIGINT,
            UNIQUE(id,publication_id),
            FOREIGN KEY(publication_id,workspace_id) REFERENCES newsletter_publications(id,workspace_id) ON DELETE CASCADE
        )",
        "CREATE UNIQUE INDEX newsletter_sequences_publication_name_unique ON newsletter_sequences(publication_id,lower(name))",
        "CREATE TABLE newsletter_sequence_steps (
            id BIGSERIAL PRIMARY KEY,
            sequence_id BIGINT NOT NULL,
            publication_id BIGINT NOT NULL,
            position SMALLINT NOT NULL CHECK(position BETWEEN 1 AND 20),
            kind TEXT NOT NULL CHECK(kind IN ('email','wait')),
            template_id BIGINT,
            delay_days SMALLINT NOT NULL DEFAULT 0 CHECK(delay_days BETWEEN 0 AND 365),
            created_at BIGINT NOT NULL,
            UNIQUE(sequence_id,position),
            UNIQUE(id,publication_id),
            CHECK((kind='email' AND template_id IS NOT NULL AND delay_days=0) OR (kind='wait' AND template_id IS NULL AND delay_days BETWEEN 1 AND 365)),
            FOREIGN KEY(sequence_id,publication_id) REFERENCES newsletter_sequences(id,publication_id) ON DELETE CASCADE,
            FOREIGN KEY(template_id,publication_id) REFERENCES newsletter_templates(id,publication_id) ON DELETE RESTRICT
        )",
        "CREATE TABLE newsletter_sequence_runs (
            id BIGSERIAL PRIMARY KEY,
            workspace_id BIGINT NOT NULL,
            publication_id BIGINT NOT NULL,
            sequence_id BIGINT NOT NULL,
            subscriber_id BIGINT NOT NULL,
            status TEXT NOT NULL CHECK(status IN ('queued','running','waiting','completed','cancelled','failed')),
            current_step SMALLINT NOT NULL DEFAULT 0,
            workflow_run_id UUID,
            started_at BIGINT NOT NULL,
            finished_at BIGINT,
            error TEXT,
            UNIQUE(sequence_id,subscriber_id),
            FOREIGN KEY(sequence_id,publication_id) REFERENCES newsletter_sequences(id,publication_id) ON DELETE CASCADE,
            FOREIGN KEY(subscriber_id,publication_id) REFERENCES newsletter_subscribers(id,publication_id) ON DELETE CASCADE,
            FOREIGN KEY(publication_id,workspace_id) REFERENCES newsletter_publications(id,workspace_id) ON DELETE CASCADE
        )",
        "CREATE INDEX newsletter_sequence_runs_publication_status ON newsletter_sequence_runs(publication_id,status)",
        "CREATE TABLE newsletter_sequence_step_runs (
            run_id BIGINT NOT NULL REFERENCES newsletter_sequence_runs(id) ON DELETE CASCADE,
            step_id BIGINT NOT NULL REFERENCES newsletter_sequence_steps(id) ON DELETE RESTRICT,
            campaign_id BIGINT NOT NULL REFERENCES newsletter_campaigns(id) ON DELETE CASCADE,
            PRIMARY KEY(run_id,step_id),
            UNIQUE(campaign_id)
        )",
        "CREATE INDEX newsletter_sequence_steps_publication_position ON newsletter_sequence_steps(publication_id,sequence_id,position)",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
