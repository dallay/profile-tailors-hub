//! Local idempotent projection of workspace events.

use laravel::db::Transaction;

use crate::outbox::Envelope;

pub async fn apply(tx: &mut Transaction<'_>, event: &Envelope) -> laravel::Result<()> {
    let (key, action) = match event.kind.as_str() {
        "identity.account_registered.v1" => ("personal_workspace_id", Some("account_registered")),
        "newsletters.changed.v1" => ("workspace_id", event.payload["action"].as_str()),
        "workspaces.changed.v1" => ("workspace_id", event.payload["action"].as_str()),
        _ => return Err(laravel::Error::msg("unhandled outbox event version")),
    };
    let id = event.payload[key]
        .as_str()
        .and_then(|value| uuid::Uuid::parse_str(value).ok())
        .ok_or_else(|| laravel::Error::msg("event has no workspace ID"))?;
    let action = action.ok_or_else(|| laravel::Error::msg("event has no activity action"))?;

    // Late events for deleted workspaces cannot recreate or retain their projection.
    tx.query(
        "INSERT INTO workspace_activity (event_id, workspace_id, action, occurred_at)
         SELECT $1, id, $2, $3 FROM workspaces WHERE id = $4
         ON CONFLICT (event_id) DO NOTHING",
    )
    .bind(event.id)
    .bind(action)
    .bind(event.occurred_at)
    .bind(id)
    .statement()
    .await?;
    Ok(())
}
