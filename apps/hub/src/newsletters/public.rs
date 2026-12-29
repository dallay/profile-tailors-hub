use laravel::{db, validation::Validate};
use sha2::{Digest, Sha256};

use super::ports::{DeliveryMode, MailError, MailReceipt, Mailer, OutboundMessage};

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

pub(crate) async fn publication(
    workspace: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
) -> laravel::Result<Option<super::publications::Publication>> {
    db::transaction(async move |tx| {
        let workspace = tx
            .query("SELECT id FROM workspaces WHERE id=$1 AND archived_at IS NULL")
            .bind(workspace)
            .select_one()
            .await?
            .map(|row| row.try_get::<uuid::Uuid>("id"))
            .transpose()?;
        let Some(workspace) = workspace else {
            return Ok(None);
        };
        super::publications::find(tx, workspace, publication_id).await
    })
    .await
}

pub(crate) async fn request(
    workspace: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
    referral_code: Option<String>,
    input: Request,
) -> laravel::Result<Option<String>> {
    let email = input.email.trim().to_ascii_lowercase();
    let referral_code = referral_code
        .map(|code| code.trim().to_ascii_lowercase())
        .filter(|code| code.len() <= 64 && code.chars().all(|ch| ch.is_ascii_hexdigit() || ch == '-'));
    if !input.consent || (Email { email: email.clone() }).validate().await.is_err() {
        return Err(laravel::abort(422));
    }
    let mut random = [0u8; 32];
    getrandom::fill(&mut random).map_err(|_| laravel::abort(500))?;
    let token = random.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let hashed = digest(&token);
    db::transaction(async move |tx| {
        let active = tx
            .query("SELECT id FROM workspaces WHERE id=$1 AND archived_at IS NULL FOR UPDATE")
            .bind(workspace)
            .select_one()
            .await?;
        if active.is_none() {
            return Ok(None);
        }
        let publication = super::publications::find(tx, workspace, publication_id)
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        super::lock_address(tx, &email).await?;
        let suppressed = tx
            .query("SELECT 1 FROM newsletter_global_suppressions WHERE email=$1")
            .bind(&email)
            .select_one()
            .await?
            .is_some();
        if suppressed {
            return Ok(None);
        }
        let referred_by = if let Some(code) = referral_code.as_deref() {
            tx.query("SELECT id FROM newsletter_subscribers WHERE publication_id=$1 AND referral_code=$2 AND email<>$3 AND status='subscribed'")
                .bind(publication.id)
                .bind(code)
                .bind(&email)
                .select_one()
                .await?
                .map(|row| row.try_get::<uuid::Uuid>("id"))
                .transpose()?
        } else {
            None
        };
        let current = tx
            .query("SELECT id,status,confirmation_digest,confirmation_expires FROM newsletter_subscribers WHERE publication_id=$1 AND email=$2 FOR UPDATE")
            .bind(publication.id)
            .bind(&email)
            .select_one()
            .await?;
        let current_subscriber = match current {
            Some(row) => Some((
                row.try_get::<uuid::Uuid>("id")?,
                row.try_get::<String>("status")?,
                row.try_get::<Option<String>>("confirmation_digest")?,
                row.try_get::<Option<i64>>("confirmation_expires")?,
            )),
            None => None,
        };
        let now = laravel::now().timestamp().as_second();
        if let Some((subscriber, status, Some(current_digest), Some(expires))) = current_subscriber.as_ref()
            && status == "pending"
            && expires > &now
        {
            let existing = tx
                .query("SELECT provider_ref,send_state FROM newsletter_confirmation_messages WHERE subscriber_id=$1 AND confirmation_digest=$2")
                .bind(subscriber)
                .bind(current_digest)
                .select_one()
                .await?;
            return match existing {
                Some(row) if row.try_get::<String>("send_state")? == "pending" => {
                    Ok(Some(row.try_get("provider_ref")?))
                }
                _ => Ok(None),
            };
        }
        tx.query("DELETE FROM newsletter_provider_suppressions ps USING newsletter_subscribers s WHERE ps.subscriber_id=s.id AND ps.workspace_id=s.workspace_id AND s.publication_id=$1 AND s.email=$2")
            .bind(publication.id).bind(&email).statement().await?;
        let row=tx.query("INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status,confirmation_digest,confirmation_expires,referred_by)
           VALUES($1,$2,$3,'public form',$4,'pending',$5,$6,$7)
           ON CONFLICT(publication_id,email) DO UPDATE SET status='pending',confirmation_digest=excluded.confirmation_digest,confirmation_expires=excluded.confirmation_expires,
            consent_generation=newsletter_subscribers.consent_generation + CASE WHEN newsletter_subscribers.status='unsubscribed' THEN 1 ELSE 0 END
           WHERE newsletter_subscribers.status IN ('pending','unsubscribed') RETURNING id")
           .bind(workspace).bind(publication.id).bind(&email).bind(now).bind(&hashed).bind(now+86400).bind(referred_by).select_one().await?;
        let Some(row) = row else {
            return Ok(None);
        };
        let mut bytes = [0u8; 16];
        getrandom::fill(&mut bytes).map_err(|_| laravel::abort(500))?;
        let reference = bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
        let recipient_encrypted = laravel::crypt::encrypt(email.clone())?;
        let token_encrypted = laravel::crypt::encrypt(token)?;
        tx.query("INSERT INTO newsletter_confirmation_messages(provider_ref,subscriber_id,recipient_encrypted,confirmation_digest,token_encrypted,send_state) VALUES($1,$2,$3,$4,$5,'pending')")
            .bind(&reference)
            .bind(row.try_get::<uuid::Uuid>("id")?)
            .bind(recipient_encrypted)
            .bind(&hashed)
            .bind(token_encrypted)
            .statement()
            .await?;
        Ok(Some(reference))
    })
    .await
}

const MAX_CONFIRMATION_ATTEMPTS: i32 = 5;
const BASE_CONFIRMATION_RETRY_SECONDS: i64 = 30;
const MAX_CONFIRMATION_BACKOFF_SECONDS: i64 = 3600;
const STALE_CONFIRMATION_CLAIM_SECONDS: i64 = 300;

fn confirmation_retry_delay_seconds(attempt: i32, retry_after_seconds: Option<i64>) -> i64 {
    let exponent = attempt.saturating_sub(1).clamp(0, 7) as u32;
    let backoff = BASE_CONFIRMATION_RETRY_SECONDS
        .saturating_mul(1_i64 << exponent)
        .min(MAX_CONFIRMATION_BACKOFF_SECONDS);
    retry_after_seconds.unwrap_or_default().max(backoff)
}

pub(crate) async fn dispatch_pending_confirmations_with(mailer: &impl Mailer) -> laravel::Result<()> {
    let stale_before = laravel::now()
        .timestamp()
        .as_second()
        .saturating_sub(STALE_CONFIRMATION_CLAIM_SECONDS);
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_confirmation_messages SET send_state='uncertain' WHERE send_state='sending' AND claimed_at<$1")
            .bind(stale_before)
            .statement()
            .await?;
        Ok(())
    })
    .await?;

    for _ in 0..100 {
        if !dispatch_one_confirmation_with(None, mailer).await? {
            break;
        }
    }
    Ok(())
}

pub(super) async fn dispatch_confirmation_with(reference: &str, mailer: &impl Mailer) -> laravel::Result<()> {
    dispatch_one_confirmation_with(Some(reference), mailer).await?;
    Ok(())
}

// Invalid payload framing or an absent value cannot become a usable secret. An
// authenticated decryption failure might instead be a temporarily unavailable key.
enum ConfirmationSecretError {
    Invalid,
    Unavailable,
}

fn confirmation_secret(encrypted: Option<String>) -> Result<String, ConfirmationSecretError> {
    let encrypted = encrypted.ok_or(ConfirmationSecretError::Invalid)?;
    laravel::crypt::decrypt(&encrypted).map_err(|error| {
        if error.chain().any(|cause| {
            matches!(
                cause.downcast_ref::<laravel::crypt::DecryptError>(),
                Some(laravel::crypt::DecryptError::InvalidPayload)
            )
        }) {
            ConfirmationSecretError::Invalid
        } else {
            ConfirmationSecretError::Unavailable
        }
    })
}

async fn finish_pending_confirmation(
    tx: &mut db::Transaction<'_>,
    reference: &str,
    state: &str,
    retry_at: Option<i64>,
) -> laravel::Result<()> {
    tx.query("UPDATE newsletter_confirmation_messages SET send_state=$1,claimed_at=NULL,retry_at=$2 WHERE provider_ref=$3 AND send_state='pending'")
        .bind(state).bind(retry_at).bind(reference).statement().await?;
    Ok(())
}

async fn dispatch_one_confirmation_with(reference: Option<&str>, mailer: &impl Mailer) -> laravel::Result<bool> {
    let reference = reference.map(str::to_owned);
    let now = laravel::now().timestamp().as_second();
    let claim = db::transaction(async move |tx| {
        let row = tx
            .query("SELECT provider_ref,subscriber_id,recipient_encrypted,confirmation_digest,token_encrypted,attempts FROM newsletter_confirmation_messages WHERE send_state='pending' AND (retry_at IS NULL OR retry_at<=$2) AND ($1::TEXT IS NULL OR provider_ref=$1) ORDER BY provider_ref LIMIT 1 FOR UPDATE SKIP LOCKED")
            .bind(reference)
            .bind(now)
            .select_one()
            .await?;
        let Some(row) = row else {
            return Ok(None);
        };
        let reference: String = row.try_get("provider_ref")?;
        let subscriber: Option<uuid::Uuid> = row.try_get("subscriber_id")?;
        // Acquire the current subscriber/workspace without waiting. Its locked
        // email is the address lock key; corrupt historical ciphertext is never
        // needed to cancel an invalid or revoked confirmation.
        let locked = if let Some(subscriber) = subscriber {
            tx.query("SELECT s.email FROM newsletter_subscribers s JOIN workspaces w ON w.id=s.workspace_id WHERE s.id=$1 FOR UPDATE OF s SKIP LOCKED FOR SHARE OF w SKIP LOCKED")
                .bind(subscriber).select_one().await?
        } else { None };
        let Some(locked) = locked else {
            let exists = if let Some(subscriber) = subscriber {
                tx.query("SELECT 1 FROM newsletter_subscribers s JOIN workspaces w ON w.id=s.workspace_id WHERE s.id=$1")
                    .bind(subscriber).select_one().await?.is_some()
            } else { false };
            if exists {
                finish_pending_confirmation(tx, &reference, "pending", Some(laravel::now().timestamp().as_second() + BASE_CONFIRMATION_RETRY_SECONDS)).await?;
            } else {
                finish_pending_confirmation(tx, &reference, "cancelled", None).await?;
            }
            return Ok(Some((reference, None)));
        };
        let email: String = locked.try_get("email")?;
        let address_locked = tx.query("SELECT pg_try_advisory_xact_lock(hashtextextended('newsletter-address:' || $1,0)) AS locked")
            .bind(&email).select_one().await?.ok_or_else(|| laravel::abort(500))?.try_get::<bool>("locked")?;
        if !address_locked {
            finish_pending_confirmation(tx, &reference, "pending", Some(laravel::now().timestamp().as_second() + BASE_CONFIRMATION_RETRY_SECONDS)).await?;
            return Ok(Some((reference, None)));
        }
        // Read suppressions after both guards are held, not from a snapshot taken
        // before another transaction completed a suppression mutation.
        let current = tx.query("SELECT s.status,s.confirmation_digest,s.confirmation_expires,s.workspace_id,s.publication_id,w.archived_at,(EXISTS(SELECT 1 FROM newsletter_global_suppressions g WHERE g.email=s.email) OR EXISTS(SELECT 1 FROM newsletter_provider_suppressions ps WHERE ps.workspace_id=s.workspace_id AND ps.subscriber_id=s.id)) AS suppressed FROM newsletter_subscribers s JOIN workspaces w ON w.id=s.workspace_id WHERE s.id=$1")
            .bind(subscriber).select_one().await?.ok_or_else(|| laravel::abort(500))?;
        let current_digest: Option<String> = current.try_get("confirmation_digest")?;
        let expires: Option<i64> = current.try_get("confirmation_expires")?;
        let message_digest: Option<String> = row.try_get("confirmation_digest")?;
        let now = laravel::now().timestamp().as_second();
        let valid = current.try_get::<String>("status")? == "pending"
            && current_digest.is_some()
            && expires.is_some_and(|expires| expires > now)
            && current.try_get::<Option<i64>>("archived_at")?.is_none()
            && !current.try_get::<bool>("suppressed")?;
        if !valid || (message_digest.is_some() && message_digest != current_digest) {
            finish_pending_confirmation(tx, &reference, "cancelled", None).await?;
            return Ok(Some((reference, None)));
        }
        if message_digest.is_none() {
            tracing::warn!("Missing stored newsletter confirmation digest");
            finish_pending_confirmation(tx, &reference, "failed", None).await?;
            return Ok(Some((reference, None)));
        }
        let secrets = (confirmation_secret(row.try_get("recipient_encrypted")?), confirmation_secret(row.try_get("token_encrypted")?));
        let (recipient, token) = match secrets {
            (Ok(recipient), Ok(token)) => (recipient, token),
            (Err(ConfirmationSecretError::Invalid), _) | (_, Err(ConfirmationSecretError::Invalid)) => {
                tracing::warn!("Invalid stored newsletter confirmation payload");
                finish_pending_confirmation(tx, &reference, "failed", None).await?;
                return Ok(Some((reference, None)));
            }
            _ => {
                // A missing/rotated key may be restored. Defer at most to the
                // current consent expiry, without spending a provider attempt.
                tracing::warn!("Newsletter confirmation payload unavailable for decryption");
                let retry_at = expires.unwrap_or(now).min(now + STALE_CONFIRMATION_CLAIM_SECONDS);
                finish_pending_confirmation(tx, &reference, "pending", Some(retry_at)).await?;
                return Ok(Some((reference, None)));
            }
        };
        if recipient != email {
            finish_pending_confirmation(tx, &reference, "cancelled", None).await?;
            return Ok(Some((reference, None)));
        }
        if message_digest.as_deref() != Some(self::digest(&token).as_str()) {
            tracing::warn!("Invalid stored newsletter confirmation digest");
            finish_pending_confirmation(tx, &reference, "failed", None).await?;
            return Ok(Some((reference, None)));
        }
        let workspace: uuid::Uuid = current.try_get("workspace_id")?;
        let publication: uuid::Uuid = current.try_get("publication_id")?;
        let sender = tx
            .query(
                "SELECT ps.from_name,ps.from_email,d.status AS domain_status
                 FROM newsletter_publication_senders ps
                 JOIN newsletter_domains d ON d.id=ps.domain_id AND d.workspace_id=ps.workspace_id
                 WHERE ps.workspace_id=$1 AND ps.publication_id=$2",
            )
            .bind(workspace)
            .bind(publication)
            .select_one()
            .await?;
        let from_name = sender.as_ref().map(|row| row.try_get::<String>("from_name")).transpose()?;
        let from_email = sender.as_ref().map(|row| row.try_get::<String>("from_email")).transpose()?;
        let sender_domain_verified = match sender.as_ref() {
            Some(row) => row.try_get::<String>("domain_status")? == "verified",
            None => true,
        };
        let claimed_at = laravel::now().timestamp().as_second();
        if expires.is_none_or(|expires| expires <= claimed_at) {
            finish_pending_confirmation(tx, &reference, "cancelled", None).await?;
            return Ok(Some((reference, None)));
        }
        let attempt: i32 = row.try_get::<i32>("attempts")?.saturating_add(1);
        tx.query("UPDATE newsletter_confirmation_messages SET send_state='sending',claimed_at=$1,attempts=$2,retry_at=NULL WHERE provider_ref=$3 AND send_state='pending'")
            .bind(claimed_at)
            .bind(attempt)
            .bind(&reference)
            .statement()
            .await?;
        let base = laravel::config().app.url.trim_end_matches('/').to_owned();
        let link = format!("{base}/newsletters/confirm/{token}");
        Ok(Some((
            reference.clone(),
            Some((
                attempt,
                OutboundMessage {
                    workspace_id: workspace,
                    publication_id: publication,
                    idempotency_key: format!("newsletter-confirmation-{reference}"),
                    from_name,
                    from_email,
                    sender_domain_verified,
                    recipient,
                    subject: "Confirm your newsletter subscription".to_owned(),
                    text: format!(
                        "Confirm your subscription by opening this link:\n\n{link}\n\nIf you did not request this, ignore this message. The link expires in 24 hours."
                    ),
                    headers: Vec::new(),
                    tags: vec![
                        ("newsletter_delivery".to_owned(), reference),
                        ("newsletter_confirmation".to_owned(), "public_signup".to_owned()),
                    ],
                },
            )),
        )))
    })
    .await?;
    let Some((reference, delivery)) = claim else {
        return Ok(false);
    };
    let Some((attempt, message)) = delivery else {
        return Ok(true);
    };
    let (send_state, retry_at): (&str, Option<i64>) = match mailer.deliver(message, DeliveryMode::Immediate).await {
        Ok(MailReceipt { .. }) => ("accepted", None),
        Err(MailError::Rejected) => ("failed", None),
        Err(MailError::Ambiguous) => ("uncertain", None),
        Err(MailError::RateLimited { retry_after_seconds }) if attempt < MAX_CONFIRMATION_ATTEMPTS => (
            "pending",
            Some(
                laravel::now()
                    .timestamp()
                    .as_second()
                    .saturating_add(confirmation_retry_delay_seconds(attempt, retry_after_seconds)),
            ),
        ),
        Err(MailError::RateLimited { .. }) => ("failed", None),
    };
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_confirmation_messages SET send_state=$1,claimed_at=NULL,retry_at=$2 WHERE provider_ref=$3 AND send_state IN ('sending','uncertain') AND attempts=$4")
            .bind(send_state)
            .bind(retry_at)
            .bind(reference)
            .bind(attempt)
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    Ok(true)
}

pub(crate) async fn confirm(token: &str) -> laravel::Result<()> {
    if token.len() != 64 || !token.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(laravel::abort(404));
    }
    let hash = digest(token);
    let updated = db::transaction(async move |tx| {
        let lookup_time = laravel::now().timestamp().as_second();
        let subscriber = tx
            .query("SELECT id,email,workspace_id,publication_id FROM newsletter_subscribers WHERE confirmation_digest=$1 AND confirmation_expires>$2 AND status='pending'")
            .bind(&hash)
            .bind(lookup_time)
            .select_one()
            .await?;
        let Some(subscriber) = subscriber else {
            return Ok(false);
        };
        let email: String = subscriber.try_get("email")?;
        super::lock_address(tx, &email).await?;
        let confirmed_at = laravel::now().timestamp().as_second();
        let updated = tx.query("UPDATE newsletter_subscribers SET status='subscribed',consented_at=$1,consent_source='confirmed public form',unsubscribed_at=NULL,confirmation_digest=NULL,confirmation_expires=NULL
          WHERE confirmation_digest=$2 AND confirmation_expires>$1 AND status='pending' AND NOT EXISTS (SELECT FROM newsletter_provider_suppressions WHERE subscriber_id=newsletter_subscribers.id AND workspace_id=newsletter_subscribers.workspace_id) AND NOT EXISTS (SELECT FROM newsletter_global_suppressions WHERE email=newsletter_subscribers.email) AND EXISTS (SELECT FROM workspaces WHERE id=workspace_id AND archived_at IS NULL) RETURNING id,workspace_id,publication_id")
            .bind(confirmed_at)
            .bind(hash)
            .select_one()
            .await?;
        let Some(updated) = updated else {
            return Ok(false);
        };
        let subscriber: uuid::Uuid = updated.try_get("id")?;
        let workspace: uuid::Uuid = updated.try_get("workspace_id")?;
        let publication: uuid::Uuid = updated.try_get("publication_id")?;
        super::sequences::start_for_subscriber(tx, workspace, publication, subscriber).await?;
        Ok(true)
    })
    .await?;
    if updated { Ok(()) } else { Err(laravel::abort(404)) }
}

#[cfg(test)]
mod tests {
    use super::{Request, dispatch_pending_confirmations_with};
    async fn request(
        workspace: uuid::Uuid,
        publication: Option<uuid::Uuid>,
        referral: Option<String>,
        input: Request,
        mailer: &impl Mailer,
    ) -> laravel::Result<()> {
        if let Some(reference) = super::request(workspace, publication, referral, input).await? {
            super::dispatch_confirmation_with(&reference, mailer).await?;
        }
        Ok(())
    }
    use crate::newsletters::ports::{DeliveryMode, MailError, MailReceipt, Mailer, OutboundMessage};
    use laravel::{db, testing::prelude::*};

    async fn create_workspace() -> laravel::Result<uuid::Uuid> {
        db::transaction(async |tx| {
            let workspace: uuid::Uuid = tx.query("INSERT INTO workspaces(name,created_at,updated_at) VALUES('Confirmation outbox',NOW(),NOW()) RETURNING id")
                .select_one()
                .await?
                .unwrap()
                .try_get::<uuid::Uuid>("id")?;
            let now = laravel::now().timestamp().as_second();
            tx.query("INSERT INTO newsletter_publications(workspace_id,name,created_at,updated_at) VALUES($1,'Main publication',$2,$2)")
                .bind(workspace)
                .bind(now)
                .statement()
                .await?;
            Ok(workspace)
        })
        .await
    }

    async fn confirmation_state(reference: &str) -> laravel::Result<(String, i32, Option<i64>)> {
        let reference = reference.to_owned();
        db::transaction(async move |tx| {
            let row = tx
                .query(
                    "SELECT send_state,attempts,retry_at FROM newsletter_confirmation_messages WHERE provider_ref=$1",
                )
                .bind(reference)
                .select_one()
                .await?
                .unwrap();
            Ok((
                row.try_get("send_state")?,
                row.try_get("attempts")?,
                row.try_get("retry_at")?,
            ))
        })
        .await
    }

    async fn insert_pending_confirmation(workspace: uuid::Uuid, reference: &str, email: &str) -> laravel::Result<()> {
        let token = super::digest(email);
        let digest = super::digest(&token);
        let message_digest = digest.clone();
        let recipient_encrypted = laravel::crypt::encrypt(email.to_owned())?;
        let token_encrypted = laravel::crypt::encrypt(token)?;
        let now = laravel::now().timestamp().as_second();
        let reference = reference.to_owned();
        let email = email.to_owned();
        db::transaction(async move |tx| {
            let publication: uuid::Uuid = tx
                .query("SELECT id FROM newsletter_publications WHERE workspace_id=$1 ORDER BY id LIMIT 1")
                .bind(workspace)
                .select_one()
                .await?
                .unwrap()
                .try_get("id")?;
            let subscriber = tx
                .query("INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status,confirmation_digest,confirmation_expires) VALUES($1,$2,$3,'test',$4,'pending',$5,$6) RETURNING id")
                .bind(workspace)
                .bind(publication)
                .bind(email)
                .bind(now)
                .bind(digest)
                .bind(now + 86_400)
                .select_one()
                .await?
                .unwrap();
            let subscriber: uuid::Uuid = subscriber.try_get("id")?;
            tx.query("INSERT INTO newsletter_confirmation_messages(provider_ref,subscriber_id,recipient_encrypted,confirmation_digest,token_encrypted,send_state) VALUES($1,$2,$3,$4,$5,'pending')")
                .bind(reference)
                .bind(subscriber)
                .bind(recipient_encrypted)
                .bind(message_digest)
                .bind(token_encrypted)
                .statement()
                .await?;
            Ok(())
        })
        .await
    }

    struct RejectingMailer;

    impl Mailer for RejectingMailer {
        async fn deliver(&self, _: OutboundMessage, _: DeliveryMode) -> Result<MailReceipt, MailError> {
            Err(MailError::Rejected)
        }
    }

    #[derive(Default)]
    struct RateLimitedMailer {
        attempts: std::sync::atomic::AtomicUsize,
        retry_after_seconds: Option<i64>,
    }

    impl Mailer for RateLimitedMailer {
        async fn deliver(&self, _: OutboundMessage, _: DeliveryMode) -> Result<MailReceipt, MailError> {
            self.attempts.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Err(MailError::RateLimited {
                retry_after_seconds: self.retry_after_seconds,
            })
        }
    }

    #[derive(Default)]
    struct AcceptingMailer(std::sync::atomic::AtomicUsize);

    impl Mailer for AcceptingMailer {
        async fn deliver(&self, _: OutboundMessage, _: DeliveryMode) -> Result<MailReceipt, MailError> {
            self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(MailReceipt {
                provider_message_id: None,
            })
        }
    }

    struct RejectFirstConfirmationMailer;

    impl Mailer for RejectFirstConfirmationMailer {
        async fn deliver(&self, message: OutboundMessage, _: DeliveryMode) -> Result<MailReceipt, MailError> {
            if message.recipient == "first-confirmation@example.test" {
                Err(MailError::Rejected)
            } else {
                Ok(MailReceipt {
                    provider_message_id: None,
                })
            }
        }
    }

    #[laravel::test(app = crate::testing::create)]
    async fn rejected_confirmation_delivery_is_terminal(app: Application) -> laravel::Result<()> {
        let workspace = create_workspace().await?;

        request(
            workspace,
            None,
            None,
            Request {
                email: "durable-confirmation@example.test".to_owned(),
                consent: true,
            },
            &RejectingMailer,
        )
        .await?;

        app.assert_database_has(
            "newsletter_subscribers",
            json!({"email":"durable-confirmation@example.test","status":"pending"}),
        )
        .await;
        app.assert_database_count("newsletter_confirmation_messages", 1).await;
        app.assert_database_has("newsletter_confirmation_messages", json!({"send_state":"failed"}))
            .await;
        Ok(())
    }

    #[laravel::test(app = crate::testing::create)]
    async fn explicit_rate_limits_retry_with_backoff_and_stop_after_five_attempts(
        app: Application,
    ) -> laravel::Result<()> {
        app.freeze_time();
        let workspace = create_workspace().await?;
        let mailer = RateLimitedMailer::default();

        request(
            workspace,
            None,
            None,
            Request {
                email: "rate-limited-confirmation@example.test".to_owned(),
                consent: true,
            },
            &mailer,
        )
        .await?;
        let reference: String = db::table("newsletter_confirmation_messages")
            .value("provider_ref")
            .await?
            .unwrap();
        let now = laravel::now().timestamp().as_second();
        assert_eq!(
            confirmation_state(&reference).await?,
            ("pending".to_owned(), 1, Some(now + 30))
        );

        request(
            workspace,
            None,
            None,
            Request {
                email: "rate-limited-confirmation@example.test".to_owned(),
                consent: true,
            },
            &mailer,
        )
        .await?;
        dispatch_pending_confirmations_with(&mailer).await?;
        assert_eq!(mailer.attempts.load(std::sync::atomic::Ordering::SeqCst), 1);

        for (attempt, delay) in [(2, 60), (3, 120), (4, 240), (5, 0)] {
            let reference_for_update = reference.clone();
            db::transaction(async move |tx| {
                tx.query("UPDATE newsletter_confirmation_messages SET retry_at=$1 WHERE provider_ref=$2")
                    .bind(now)
                    .bind(reference_for_update)
                    .statement()
                    .await?;
                Ok(())
            })
            .await?;
            dispatch_pending_confirmations_with(&mailer).await?;
            let expected = if attempt < 5 {
                ("pending".to_owned(), attempt, Some(now + delay))
            } else {
                ("failed".to_owned(), attempt, None)
            };
            assert_eq!(confirmation_state(&reference).await?, expected);
        }

        assert_eq!(mailer.attempts.load(std::sync::atomic::Ordering::SeqCst), 5);
        Ok(())
    }

    #[laravel::test(app = crate::testing::create)]
    async fn confirmation_retry_respects_retry_after(app: Application) -> laravel::Result<()> {
        app.freeze_time();
        let workspace = create_workspace().await?;
        let mailer = RateLimitedMailer {
            retry_after_seconds: Some(90),
            ..RateLimitedMailer::default()
        };

        request(
            workspace,
            None,
            None,
            Request {
                email: "retry-after-confirmation@example.test".to_owned(),
                consent: true,
            },
            &mailer,
        )
        .await?;
        let reference: String = db::table("newsletter_confirmation_messages")
            .value("provider_ref")
            .await?
            .unwrap();
        let now = laravel::now().timestamp().as_second();

        assert_eq!(
            confirmation_state(&reference).await?,
            ("pending".to_owned(), 1, Some(now + 90))
        );
        Ok(())
    }

    #[laravel::test(app = crate::testing::create)]
    async fn stale_confirmation_claims_become_uncertain_without_resending(app: Application) -> laravel::Result<()> {
        let workspace = create_workspace().await?;
        let mailer = AcceptingMailer::default();
        request(
            workspace,
            None,
            None,
            Request {
                email: "stale-confirmation@example.test".to_owned(),
                consent: true,
            },
            &mailer,
        )
        .await?;
        let reference: String = db::table("newsletter_confirmation_messages")
            .value("provider_ref")
            .await?
            .unwrap();
        let claimed_at = laravel::now().timestamp().as_second() - 301;
        db::transaction(async move |tx| {
            tx.query(
                "UPDATE newsletter_confirmation_messages SET send_state='sending',claimed_at=$1 WHERE provider_ref=$2",
            )
            .bind(claimed_at)
            .bind(reference)
            .statement()
            .await?;
            Ok(())
        })
        .await?;

        dispatch_pending_confirmations_with(&mailer).await?;

        app.assert_database_has("newsletter_confirmation_messages", json!({"send_state":"uncertain"}))
            .await;
        assert_eq!(mailer.0.load(std::sync::atomic::Ordering::SeqCst), 1);
        Ok(())
    }

    #[laravel::test(app = crate::testing::create)]
    async fn rejected_confirmation_does_not_block_later_outbox_messages(app: Application) -> laravel::Result<()> {
        let workspace = create_workspace().await?;
        insert_pending_confirmation(workspace, "a-confirmation", "first-confirmation@example.test").await?;
        insert_pending_confirmation(workspace, "b-confirmation", "second-confirmation@example.test").await?;

        dispatch_pending_confirmations_with(&RejectFirstConfirmationMailer).await?;

        app.assert_database_has(
            "newsletter_confirmation_messages",
            json!({"provider_ref":"a-confirmation","send_state":"failed"}),
        )
        .await;
        app.assert_database_has(
            "newsletter_confirmation_messages",
            json!({"provider_ref":"b-confirmation","send_state":"accepted"}),
        )
        .await;
        Ok(())
    }
    #[laravel::test(app = crate::testing::create)]
    async fn dispatch_rechecks_each_authorization_condition(app: Application) -> laravel::Result<()> {
        let workspace = create_workspace().await?;
        for (reference, email) in [
            ("expired", "expired@example.test"),
            ("rotated", "rotated@example.test"),
            ("mailbox", "mailbox@example.test"),
            ("global", "global@example.test"),
            ("local", "local@example.test"),
            ("deleted", "deleted@example.test"),
            ("allowed", "allowed@example.test"),
        ] {
            insert_pending_confirmation(workspace, reference, email).await?;
        }
        let archived_workspace = create_workspace().await?;
        insert_pending_confirmation(archived_workspace, "archived", "archived@example.test").await?;
        db::transaction(async move |tx| {
            tx.query("UPDATE newsletter_subscribers SET confirmation_expires=0 WHERE email='expired@example.test'").statement().await?;
            tx.query("UPDATE newsletter_subscribers SET confirmation_digest='later-cycle',consent_generation=consent_generation+1 WHERE email='rotated@example.test'").statement().await?;
            tx.query("UPDATE newsletter_subscribers SET email='replacement@example.test' WHERE email='mailbox@example.test'").statement().await?;
            tx.query("INSERT INTO newsletter_global_suppressions(email,reason,created_at) VALUES('global@example.test','complained',1)").statement().await?;
            tx.query("INSERT INTO newsletter_provider_suppressions(workspace_id,subscriber_id,reason,created_at) SELECT workspace_id,id,'bounced',1 FROM newsletter_subscribers WHERE email='local@example.test'").statement().await?;
            tx.query("DELETE FROM newsletter_subscribers WHERE email='deleted@example.test'").statement().await?;
            tx.query("UPDATE workspaces SET archived_at=1 WHERE id=$1").bind(archived_workspace).statement().await?;
            Ok(())
        }).await?;
        let mailer = AcceptingMailer::default();
        dispatch_pending_confirmations_with(&mailer).await?;
        assert_eq!(mailer.0.load(std::sync::atomic::Ordering::SeqCst), 1);
        for reference in [
            "expired", "rotated", "mailbox", "global", "local", "deleted", "archived",
        ] {
            assert_eq!(confirmation_state(reference).await?, ("cancelled".to_owned(), 0, None));
        }
        assert_eq!(confirmation_state("allowed").await?, ("accepted".to_owned(), 1, None));
        app.assert_database_count("newsletter_confirmation_messages", 8).await;
        Ok(())
    }

    struct AmbiguousMailer;
    impl Mailer for AmbiguousMailer {
        async fn deliver(&self, _: OutboundMessage, mode: DeliveryMode) -> Result<MailReceipt, MailError> {
            assert!(matches!(mode, DeliveryMode::Immediate));
            Err(MailError::Ambiguous)
        }
    }

    #[laravel::test(app = crate::testing::create)]
    async fn unknown_transport_outcome_is_not_replayed(_app: Application) -> laravel::Result<()> {
        let workspace = create_workspace().await?;
        insert_pending_confirmation(workspace, "unknown", "unknown@example.test").await?;
        dispatch_pending_confirmations_with(&AmbiguousMailer).await?;
        assert_eq!(confirmation_state("unknown").await?, ("uncertain".to_owned(), 1, None));
        let mailer = AcceptingMailer::default();
        dispatch_pending_confirmations_with(&mailer).await?;
        assert_eq!(mailer.0.load(std::sync::atomic::Ordering::SeqCst), 0);
        Ok(())
    }
    #[laravel::test(app = crate::testing::create)]
    async fn malformed_outbox_payloads_cannot_starve_later_confirmations(_app: Application) -> laravel::Result<()> {
        let workspace = create_workspace().await?;
        for (reference, email) in [
            ("a-revoked", "revoked@example.test"),
            ("b-expired", "expired@example.test"),
            ("c-deleted", "deleted@example.test"),
            ("d-null", "null@example.test"),
            ("e-malformed", "malformed@example.test"),
            ("f-bad-recipient", "bad-recipient@example.test"),
            ("g-bad-digest", "bad-digest@example.test"),
            ("z-allowed", "allowed@example.test"),
        ] {
            insert_pending_confirmation(workspace, reference, email).await?;
        }
        let wrong_token = laravel::crypt::encrypt("different-token".to_owned())?;
        db::transaction(async move |tx| {
            tx.query("UPDATE newsletter_subscribers SET status='unsubscribed',confirmation_digest=NULL,confirmation_expires=NULL WHERE email='revoked@example.test'").statement().await?;
            tx.query("UPDATE newsletter_subscribers SET confirmation_expires=0 WHERE email='expired@example.test'").statement().await?;
            tx.query("DELETE FROM newsletter_subscribers WHERE email='deleted@example.test'").statement().await?;
            tx.query("UPDATE newsletter_confirmation_messages SET token_encrypted=NULL WHERE provider_ref IN ('a-revoked','d-null')").statement().await?;
            tx.query("UPDATE newsletter_confirmation_messages SET token_encrypted='malformed' WHERE provider_ref IN ('b-expired','c-deleted','e-malformed')").statement().await?;
            tx.query("UPDATE newsletter_confirmation_messages SET recipient_encrypted='malformed' WHERE provider_ref='f-bad-recipient'").statement().await?;
            tx.query("UPDATE newsletter_confirmation_messages SET token_encrypted=$1 WHERE provider_ref='g-bad-digest'").bind(wrong_token).statement().await?;
            Ok(())
        }).await?;
        let mailer = AcceptingMailer::default();
        dispatch_pending_confirmations_with(&mailer).await?;
        for reference in ["a-revoked", "b-expired", "c-deleted"] {
            assert_eq!(confirmation_state(reference).await?, ("cancelled".to_owned(), 0, None));
        }
        for reference in ["d-null", "e-malformed", "f-bad-recipient", "g-bad-digest"] {
            assert_eq!(confirmation_state(reference).await?, ("failed".to_owned(), 0, None));
        }
        assert_eq!(confirmation_state("z-allowed").await?, ("accepted".to_owned(), 1, None));
        assert_eq!(mailer.0.load(std::sync::atomic::Ordering::SeqCst), 1);
        Ok(())
    }
    #[laravel::test(app = crate::testing::create)]
    async fn unavailable_key_defers_without_attempt_and_recovers_or_expires(app: Application) -> laravel::Result<()> {
        app.freeze_time();
        let now = laravel::now().timestamp().as_second();
        let workspace = create_workspace().await?;
        for (reference, email) in [
            ("a-rotated", "rotated-key@example.test"),
            ("b-expiring", "expiring-key@example.test"),
            ("z-allowed", "healthy-key@example.test"),
        ] {
            insert_pending_confirmation(workspace, reference, email).await?;
        }
        let cipher = laravel::config().app.cipher;
        let old_key = laravel::crypt::Encrypter::new(laravel::crypt::Encrypter::generate_key(cipher), cipher)?;
        let token = super::digest("rotated-key@example.test");
        let unavailable = old_key.encrypt(&token)?;
        let restored = laravel::crypt::encrypt(&token)?;
        let expiring = old_key.encrypt(super::digest("expiring-key@example.test"))?;
        db::transaction(async move |tx| {
            tx.query("UPDATE newsletter_confirmation_messages SET token_encrypted=$1 WHERE provider_ref='a-rotated'")
                .bind(unavailable)
                .statement()
                .await?;
            tx.query("UPDATE newsletter_confirmation_messages SET token_encrypted=$1 WHERE provider_ref='b-expiring'")
                .bind(expiring)
                .statement()
                .await?;
            tx.query(
                "UPDATE newsletter_subscribers SET confirmation_expires=$1 WHERE email='expiring-key@example.test'",
            )
            .bind(now + 1)
            .statement()
            .await?;
            Ok(())
        })
        .await?;
        let mailer = AcceptingMailer::default();
        dispatch_pending_confirmations_with(&mailer).await?;
        assert_eq!(
            confirmation_state("a-rotated").await?,
            ("pending".to_owned(), 0, Some(now + 300))
        );
        assert_eq!(
            confirmation_state("b-expiring").await?,
            ("pending".to_owned(), 0, Some(now + 1))
        );
        assert_eq!(confirmation_state("z-allowed").await?, ("accepted".to_owned(), 1, None));
        assert_eq!(mailer.0.load(std::sync::atomic::Ordering::SeqCst), 1);
        // Model re-encryption with the restored key, and the next due scheduler pass.
        db::transaction(async move |tx| {
            tx.query("UPDATE newsletter_confirmation_messages SET token_encrypted=$1,retry_at=0 WHERE provider_ref='a-rotated'").bind(restored).statement().await?;
            tx.query("UPDATE newsletter_confirmation_messages SET retry_at=0 WHERE provider_ref='b-expiring'").statement().await?;
            tx.query("UPDATE newsletter_subscribers SET confirmation_expires=$1 WHERE email='expiring-key@example.test'").bind(now).statement().await?;
            Ok(())
        }).await?;
        dispatch_pending_confirmations_with(&mailer).await?;
        assert_eq!(confirmation_state("a-rotated").await?, ("accepted".to_owned(), 1, None));
        assert_eq!(
            confirmation_state("b-expiring").await?,
            ("cancelled".to_owned(), 0, None)
        );
        assert_eq!(mailer.0.load(std::sync::atomic::Ordering::SeqCst), 2);
        Ok(())
    }
}
