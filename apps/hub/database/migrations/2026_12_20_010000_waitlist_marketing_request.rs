use laravel::db::Transaction;

/// The waitlist records a marketing request from the submitter, not a consent the address
/// owner proved. The column names now say what the row holds.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for query in [
        "ALTER TABLE waitlist_entries RENAME COLUMN marketing_consent TO marketing_requested",
        "ALTER TABLE waitlist_entries RENAME COLUMN consented_at TO requested_at",
        "ALTER TABLE waitlist_entries RENAME COLUMN consent_version TO request_version",
    ] {
        tx.query(query).statement().await?;
    }
    Ok(())
}
