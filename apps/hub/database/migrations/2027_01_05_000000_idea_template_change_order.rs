use laravel::db::Transaction;

/// Orders template changes exactly. Timestamps are whole seconds, so two saves in one second tied
/// and the list could show the older change first. A sequence numbers every save instead; existing
/// templates keep their current order. `IF NOT EXISTS` lets a database that already has the column
/// pass through unchanged.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in [
        "SET LOCAL lock_timeout = '5s'",
        "CREATE SEQUENCE IF NOT EXISTS idea_templates_change_order",
        "ALTER TABLE idea_templates ADD COLUMN IF NOT EXISTS change_order BIGINT",
        "WITH ordered AS (SELECT id FROM idea_templates WHERE change_order IS NULL ORDER BY updated_at, id)
         UPDATE idea_templates t SET change_order = nextval('idea_templates_change_order')
           FROM ordered WHERE ordered.id = t.id",
        "ALTER TABLE idea_templates
            ALTER COLUMN change_order SET DEFAULT nextval('idea_templates_change_order'),
            ALTER COLUMN change_order SET NOT NULL",
        "ALTER SEQUENCE idea_templates_change_order OWNED BY idea_templates.change_order",
        "DROP INDEX IF EXISTS idea_templates_list",
        "CREATE INDEX idea_templates_list ON idea_templates(workspace_id, change_order DESC)",
    ] {
        tx.query(statement).statement().await?;
    }
    Ok(())
}
