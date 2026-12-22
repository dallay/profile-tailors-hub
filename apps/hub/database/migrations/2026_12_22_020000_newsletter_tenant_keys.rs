use laravel::db::Transaction;

// Publication already determines workspace through the composite parent FKs.
// Inconsistent legacy rows must abort the migration, never move to a new tenant.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "ALTER TABLE newsletter_campaigns ADD UNIQUE(id,publication_id)",
        "ALTER TABLE newsletter_provider_suppressions
            DROP CONSTRAINT newsletter_provider_suppressions_subscriber_id_fkey,
            ADD FOREIGN KEY(subscriber_id,workspace_id)
                REFERENCES newsletter_subscribers(id,workspace_id) ON DELETE CASCADE",
        "ALTER TABLE newsletter_deliveries ADD COLUMN publication_id UUID",
        "UPDATE newsletter_deliveries d SET publication_id=c.publication_id
            FROM newsletter_campaigns c WHERE c.id=d.campaign_id",
        "ALTER TABLE newsletter_deliveries
            ALTER COLUMN publication_id SET NOT NULL,
            DROP CONSTRAINT newsletter_deliveries_campaign_id_fkey,
            DROP CONSTRAINT newsletter_deliveries_subscriber_id_fkey,
            ADD FOREIGN KEY(campaign_id,publication_id) REFERENCES newsletter_campaigns(id,publication_id) ON DELETE CASCADE,
            ADD FOREIGN KEY(subscriber_id,publication_id) REFERENCES newsletter_subscribers(id,publication_id) ON DELETE CASCADE",
        "CREATE INDEX newsletter_deliveries_subscriber ON newsletter_deliveries(subscriber_id,publication_id)",
        "ALTER TABLE newsletter_sequence_runs ADD UNIQUE(id,sequence_id,publication_id)",
        "ALTER TABLE newsletter_sequence_steps ADD UNIQUE(id,sequence_id)",
        "ALTER TABLE newsletter_sequence_step_runs ADD COLUMN sequence_id UUID, ADD COLUMN publication_id UUID",
        "UPDATE newsletter_sequence_step_runs s SET sequence_id=r.sequence_id, publication_id=r.publication_id
            FROM newsletter_sequence_runs r WHERE r.id=s.run_id",
        "ALTER TABLE newsletter_sequence_step_runs
            ALTER COLUMN sequence_id SET NOT NULL, ALTER COLUMN publication_id SET NOT NULL,
            DROP CONSTRAINT newsletter_sequence_step_runs_run_id_fkey,
            DROP CONSTRAINT newsletter_sequence_step_runs_step_id_fkey,
            DROP CONSTRAINT newsletter_sequence_step_runs_campaign_id_fkey,
            ADD FOREIGN KEY(run_id,sequence_id,publication_id)
                REFERENCES newsletter_sequence_runs(id,sequence_id,publication_id) ON DELETE CASCADE,
            ADD FOREIGN KEY(step_id,sequence_id) REFERENCES newsletter_sequence_steps(id,sequence_id) ON DELETE RESTRICT,
            ADD FOREIGN KEY(campaign_id,publication_id) REFERENCES newsletter_campaigns(id,publication_id) ON DELETE CASCADE",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
