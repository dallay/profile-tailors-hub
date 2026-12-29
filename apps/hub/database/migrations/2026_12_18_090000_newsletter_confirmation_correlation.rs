use laravel::db::{FromRow, Transaction};

#[derive(FromRow)]
struct Confirmation {
    provider_ref: String,
    email: String,
}

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE newsletter_confirmation_messages ADD COLUMN recipient_encrypted TEXT")
        .statement()
        .await?;
    let confirmations: Vec<Confirmation> = tx
        .query("SELECT m.provider_ref,s.email FROM newsletter_confirmation_messages m JOIN newsletter_subscribers s ON s.id=m.subscriber_id ORDER BY m.provider_ref")
        .select_as()
        .await?;
    for confirmation in confirmations {
        tx.query("UPDATE newsletter_confirmation_messages SET recipient_encrypted=$1 WHERE provider_ref=$2")
            .bind(laravel::crypt::encrypt(confirmation.email)?)
            .bind(confirmation.provider_ref)
            .statement()
            .await?;
    }
    tx.query("ALTER TABLE newsletter_confirmation_messages ALTER COLUMN recipient_encrypted SET NOT NULL, ALTER COLUMN subscriber_id DROP NOT NULL")
        .statement()
        .await?;
    tx.query("ALTER TABLE newsletter_confirmation_messages DROP CONSTRAINT newsletter_confirmation_messages_subscriber_id_fkey")
        .statement()
        .await?;
    tx.query("ALTER TABLE newsletter_confirmation_messages ADD CONSTRAINT newsletter_confirmation_messages_subscriber_id_fkey FOREIGN KEY (subscriber_id) REFERENCES newsletter_subscribers(id) ON DELETE SET NULL")
        .statement()
        .await?;
    Ok(())
}
