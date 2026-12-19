use app::outbox::{self, DomainEvent};
use laravel::db;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde::Serialize;

#[derive(Serialize)]
struct Verified {
    user_id: u64,
}

impl DomainEvent for Verified {
    const KIND: &str = "identity.account_verified.v1";

    fn stream_id(&self) -> String {
        self.user_id.to_string()
    }
}

#[laravel::test]
async fn the_event_and_business_transaction_commit_or_rollback_together(_app: Application) -> laravel::Result<()> {
    let connection = db::default_connection()?;
    let mut tx = connection.begin().await?;
    outbox::enqueue(&mut tx, &Verified { user_id: 23 }).await?;
    tx.rollback().await?;
    let count = connection
        .query("SELECT COUNT(*) FROM outbox_events")
        .scalar::<i64>()
        .await?;
    assert_eq!(count, Some(0));

    let mut tx = connection.begin().await?;
    let event_id = outbox::enqueue(&mut tx, &Verified { user_id: 42 }).await?;
    tx.commit().await?;
    assert!(
        outbox::dispatch_one(&connection, async |_, event| {
            assert_eq!(event.id, event_id);
            assert_eq!(event.kind, Verified::KIND);
            assert_eq!(event.stream_id, "42");
            assert_eq!(event.payload, json!({ "user_id": 42 }));
            assert!(event.occurred_at > 0);
            Ok(())
        })
        .await?
    );
    assert!(!outbox::dispatch_one(&connection, async |_, _| Ok(())).await?);
    Ok(())
}

#[laravel::test]
async fn the_consumer_savepoint_rolls_back_before_a_retry_is_scheduled(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let connection = db::default_connection()?;
    let mut tx = connection.begin().await?;
    let event_id = outbox::enqueue(&mut tx, &Verified { user_id: 42 }).await?;
    tx.commit().await?;

    assert!(
        outbox::dispatch_one(&connection, async |tx, _| {
            outbox::enqueue(tx, &Verified { user_id: 99 }).await?;
            Err(laravel::Error::msg("synthetic consumer failure"))
        })
        .await?
    );
    let count = connection
        .query("SELECT count(*) FROM outbox_events")
        .scalar::<i64>()
        .await?;
    assert_eq!(count, Some(1));
    assert!(!outbox::dispatch_one(&connection, async |_, _| Ok(())).await?);

    app.travel(29.seconds());
    assert!(!outbox::dispatch_one(&connection, async |_, _| Ok(())).await?);
    app.travel(1.seconds());
    connection
        .query("UPDATE outbox_events SET attempts = 9 WHERE id = $1")
        .bind(event_id)
        .statement()
        .await?;
    assert!(
        outbox::dispatch_one(&connection, async |_, _| {
            Err(laravel::Error::msg("synthetic terminal failure"))
        })
        .await?
    );
    assert_eq!(
        connection
            .query("SELECT attempts FROM outbox_events WHERE failed_at IS NOT NULL")
            .scalar::<i32>()
            .await?,
        Some(10)
    );
    assert!(!outbox::dispatch_one(&connection, async |_, _| Ok(())).await?);
    Ok(())
}
