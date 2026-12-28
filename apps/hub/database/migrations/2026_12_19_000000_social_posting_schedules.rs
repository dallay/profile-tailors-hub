use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "CREATE TABLE social_posting_schedules (
            workspace_id BIGINT NOT NULL, user_id BIGINT NOT NULL,
            network TEXT NOT NULL CHECK(network IN ('linkedin','threads')),
            enabled BOOLEAN NOT NULL DEFAULT false, time_zone TEXT NOT NULL DEFAULT 'UTC',
            PRIMARY KEY(workspace_id,user_id,network),
            FOREIGN KEY(workspace_id,user_id) REFERENCES workspace_memberships(workspace_id,user_id) ON DELETE CASCADE
        )",
        "CREATE TABLE social_posting_schedule_slots (
            workspace_id BIGINT NOT NULL, user_id BIGINT NOT NULL, network TEXT NOT NULL,
            weekday SMALLINT NOT NULL CHECK(weekday BETWEEN 1 AND 7),
            local_time TEXT NOT NULL CHECK(local_time ~ '^(?:[01][0-9]|2[0-3]):[0-5][0-9]$'),
            PRIMARY KEY(workspace_id,user_id,network,weekday,local_time),
            FOREIGN KEY(workspace_id,user_id,network)
                REFERENCES social_posting_schedules(workspace_id,user_id,network) ON DELETE CASCADE
        )",
    ] {
        tx.query(sql).statement().await?;
    }
    Ok(())
}
