//! Durable in-process event dispatch for PostgreSQL.
//!
//! The application writes the outbox row with its business mutation. A consumer's SQL
//! writes and acknowledgment commit together; keep callbacks short and use only the
//! supplied transaction. A crash or retry can invoke a handler again. Do not send mail,
//! call remote services, or perform other non-transactional effects inside the callback.
//! An external adapter needs an independent delivery record and event ID idempotency.
//! Parallel workers skip locked rows; no global or stream ordering is promised.
use laravel::db::{Connection, Transaction};
use serde::Serialize;

pub trait DomainEvent: Serialize {
    /// Stable, versioned event name, e.g. `identity.account_verified.v1`.
    const KIND: &str;
    fn stream_id(&self) -> String;
}

/// A database-assigned event ID is scoped to this application's database.
#[derive(Clone, Debug)]
pub struct Envelope {
    pub id: i64,
    pub kind: String,
    pub stream_id: String,
    pub payload: serde_json::Value,
    pub occurred_at: i64,
}

pub async fn enqueue(tx: &mut Transaction<'_>, event: &impl DomainEvent) -> laravel::Result<i64> {
    let payload = serde_json::to_string(event)?;
    tx.query(
        "INSERT INTO outbox_events (kind, stream_id, payload, occurred_at, available_at)
         VALUES ($1, $2, CAST($3 AS jsonb), $4, $4) RETURNING id",
    )
    .bind(event_kind(event))
    .bind(event.stream_id())
    .bind(payload)
    .bind(laravel::now())
    .scalar()
    .await?
    .ok_or_else(|| laravel::Error::msg("outbox insert returned no event ID"))
}

fn event_kind<E: DomainEvent>(_: &E) -> &'static str {
    E::KIND
}

/// Returns false when no event is ready; true when an event was attempted (even on
/// consumer failure). Retries are delayed; after ten failures the row remains inspectable
/// with `failed_at` set. Payload and handler errors are not logged here.
pub async fn dispatch_one<F>(connection: &Connection, handler: F) -> laravel::Result<bool>
where
    F: AsyncFnOnce(&mut Transaction<'_>, &Envelope) -> laravel::Result<()>,
{
    connection
        .transaction(async move |tx| {
            let Some(row) = tx
                .query(
                    "SELECT id, kind, stream_id, payload::text AS payload,
                            FLOOR(EXTRACT(EPOCH FROM occurred_at))::bigint AS occurred_at
                     FROM outbox_events
                     WHERE dispatched_at IS NULL AND failed_at IS NULL
                       AND available_at <= $1
                     ORDER BY available_at, id LIMIT 1 FOR UPDATE SKIP LOCKED",
                )
                .bind(laravel::now())
                .select_one()
                .await?
            else {
                return Ok(false);
            };

            let payload: String = row.try_get("payload")?;
            let event = Envelope {
                id: row.try_get("id")?,
                kind: row.try_get("kind")?,
                stream_id: row.try_get("stream_id")?,
                payload: serde_json::from_str(&payload)?,
                occurred_at: row.try_get("occurred_at")?,
            };

            let mut consumer = tx.begin().await?;
            let delivered = consumer.scope(async |tx| handler(tx, &event).await).await;
            match delivered {
                Ok(()) => {
                    consumer.commit().await?;
                    tx.query(
                        "UPDATE outbox_events
                         SET dispatched_at = $2, attempts = attempts + 1
                         WHERE id = $1 AND dispatched_at IS NULL AND failed_at IS NULL",
                    )
                    .bind(event.id)
                    .bind(laravel::now())
                    .statement()
                    .await?;
                }
                Err(_) => {
                    consumer.rollback().await?;
                    tx.query(
                        "UPDATE outbox_events
                         SET attempts = attempts + 1,
                             available_at = $2::timestamptz + INTERVAL '30 seconds',
                             failed_at = CASE WHEN attempts + 1 >= 10 THEN $2 END
                         WHERE id = $1 AND dispatched_at IS NULL AND failed_at IS NULL",
                    )
                    .bind(event.id)
                    .bind(laravel::now())
                    .statement()
                    .await?;
                    tracing::warn!(event_id = event.id, "outbox consumer failed");
                }
            }

            Ok(true)
        })
        .await
}
