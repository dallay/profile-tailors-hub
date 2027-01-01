mod laravel_mail;
pub mod operations;
pub mod reconciliation_store;
pub(crate) mod resend_api;
mod resend_reconciliation;
pub mod resend_webhook;
pub(crate) mod workspace_resend_transport;

use laravel::{
    Result,
    queue::{Queueable, job},
};

use super::{delivery, public};

pub(crate) fn delivery_enabled() -> bool {
    laravel::config()
        .section::<crate::config::services::NewsletterDelivery>()
        .enabled
}

pub async fn dispatch() -> Result<()> {
    if !delivery_enabled() {
        return Ok(());
    }
    let mailer = laravel_mail::LaravelMailer::new();
    // The fallback outbox must not depend on unrelated campaign progress. Preserve
    // both lane errors for monitoring, including the second if both fail.
    let campaigns = delivery::dispatch_with(&mailer)
        .await
        .map_err(|error| error.context("Newsletter campaign dispatch failed"));
    let confirmations = public::dispatch_pending_confirmations_with(&mailer)
        .await
        .map_err(|error| error.context("Newsletter confirmation dispatch failed"));
    match (campaigns, confirmations) {
        (Err(campaigns), Err(confirmations)) => {
            laravel::report(confirmations);
            Err(campaigns)
        }
        (Err(error), Ok(())) | (Ok(()), Err(error)) => Err(error),
        (Ok(()), Ok(())) => Ok(()),
    }
}

pub async fn dispatch_monitored() -> Result<()> {
    if !delivery_enabled() {
        return Ok(());
    }
    super::operations::monitor_dispatch(&operations::PostgresOperations, dispatch(), || {
        laravel::now().timestamp().as_second()
    })
    .await
}

pub async fn deliver_one() -> Result<bool> {
    if !delivery_enabled() {
        return Ok(false);
    }
    delivery::deliver_one_with(&laravel_mail::LaravelMailer::new()).await
}

#[derive(Queueable)]
pub struct DispatchConfirmation {
    pub reference: String,
}

#[job]
impl DispatchConfirmation {
    pub async fn handle(self) -> Result<()> {
        if !delivery_enabled() {
            return Ok(());
        }
        public::dispatch_confirmation_with(&self.reference, &laravel_mail::LaravelMailer::new()).await
    }
}

pub(crate) async fn request_subscription(
    workspace: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
    referral_code: Option<String>,
    input: public::Request,
) -> Result<()> {
    if !delivery_enabled() {
        return Err(laravel::abort(503));
    }
    if let Some(reference) = public::request(workspace, publication_id, referral_code, input).await?
        && (DispatchConfirmation { reference }).dispatch().await.is_err()
    {
        // The outbox remains pending and the scheduled dispatcher can recover it.
        tracing::warn!("Could not enqueue newsletter confirmation wakeup");
    }
    Ok(())
}

/// Reconciliation is only valid for messages sent through the configured Resend account.
pub async fn reconcile() -> Result<()> {
    if !delivery_enabled() {
        return Ok(());
    }
    let settings = laravel::config();
    let config = settings.section::<crate::config::services::ResendReconciliation>();
    if config.mailer.as_deref() == Some("resend")
        && let Some(key) = config.key.as_deref().filter(|key| !key.is_empty())
    {
        let lookup = match resend_reconciliation::ResendLookup::new(key) {
            Ok(lookup) => lookup,
            Err(_) => {
                tracing::warn!("Could not initialize Resend reconciliation client");
                return Ok(());
            }
        };
        return super::reconciliation::reconcile_with(&reconciliation_store::PostgresReconciliationStore, &lookup)
            .await;
    }
    Ok(())
}
