use laravel::{db, validation::Validate};
use sha2::{Digest, Sha256};

use super::ports::{DeliveryMode, Mailer, OutboundMessage};

#[laravel::input]
#[validate(anyone)]
pub(crate) struct Request {
    email: String,
    consent: bool,
}
#[derive(Validate)]
struct Email {
    #[validate(required, email, max_length(254))]
    email: String,
}

fn digest(value: &str) -> String {
    Sha256::digest(value.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub(crate) async fn request(workspace: u64, input: Request, mailer: &impl Mailer) -> laravel::Result<()> {
    let email = input.email.trim().to_ascii_lowercase();
    if !input.consent || (Email { email: email.clone() }).validate().await.is_err() {
        return Err(laravel::abort(422));
    }
    let mut random = [0u8; 32];
    getrandom::fill(&mut random).map_err(|_| laravel::abort(500))?;
    let token = random.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let hashed = digest(&token);
    db::transaction(async move |tx| {
        let active=tx.query("SELECT id FROM workspaces WHERE id=$1 AND archived_at IS NULL FOR UPDATE").bind(workspace).select_one().await?;
        if active.is_none(){return Ok(())}
        super::lock_address(tx,&email).await?;
        let suppressed=tx.query("SELECT 1 FROM newsletter_global_suppressions WHERE email=$1").bind(&email).select_one().await?.is_some();
        if suppressed{return Ok(())}
        let now=laravel::now().timestamp().as_second();
        let row=tx.query("INSERT INTO newsletter_subscribers(workspace_id,email,consent_source,consented_at,status,confirmation_digest,confirmation_expires)
           VALUES($1,$2,'public form', $3,'pending',$4,$5)
           ON CONFLICT(workspace_id,email) DO UPDATE SET status='pending',confirmation_digest=excluded.confirmation_digest,confirmation_expires=excluded.confirmation_expires
           WHERE newsletter_subscribers.status IN ('pending','unsubscribed') RETURNING id")
           .bind(workspace).bind(&email).bind(now).bind(hashed).bind(now+86400).select_one().await?;
        let Some(row) = row else {return Ok(())};
        // A fresh opaque tag survives token rotation without exposing the confirmation capability.
        let mut bytes = [0u8;16];
        getrandom::fill(&mut bytes).map_err(|_|laravel::abort(500))?;
        let reference = bytes.iter().map(|b|format!("{b:02x}")).collect::<String>();
        tx.query("INSERT INTO newsletter_confirmation_messages(provider_ref,subscriber_id) VALUES($1,$2)")
            .bind(&reference).bind(row.try_get::<u64>("id")?).statement().await?;
        let base = laravel::config().app.url.trim_end_matches('/').to_owned();
        let link = format!("{base}/newsletters/confirm/{token}");
        let message = OutboundMessage {
            recipient: email,
            subject: "Confirm your newsletter subscription".to_owned(),
            text: format!(
                "Confirm your subscription by opening this link:\n\n{link}\n\nIf you did not request this, ignore this message. The link expires in 24 hours."
            ),
            headers: Vec::new(),
            tags: vec![("newsletter_delivery".to_owned(),reference)],
        };
        mailer
            .deliver(message, DeliveryMode::Queued)
            .await
            .map_err(|_| laravel::abort(500))?;
        Ok(())
    }).await
}

pub(crate) async fn confirm(token: &str) -> laravel::Result<()> {
    if token.len() != 64 || !token.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(laravel::abort(404));
    }
    let hash = digest(token);
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_subscribers SET status='subscribed',consented_at=$1,consent_source='confirmed public form',unsubscribed_at=NULL,confirmation_digest=NULL,confirmation_expires=NULL
          WHERE confirmation_digest=$2 AND confirmation_expires>$1 AND status='pending' AND NOT EXISTS (SELECT FROM newsletter_provider_suppressions WHERE subscriber_id=newsletter_subscribers.id AND workspace_id=newsletter_subscribers.workspace_id) AND NOT EXISTS (SELECT FROM newsletter_global_suppressions WHERE email=newsletter_subscribers.email) AND EXISTS (SELECT FROM workspaces WHERE id=workspace_id AND archived_at IS NULL) RETURNING id")
          .bind(laravel::now().timestamp().as_second()).bind(hash).select_one().await?.ok_or_else(||laravel::abort(404))?;
        Ok(())
    }).await
}
