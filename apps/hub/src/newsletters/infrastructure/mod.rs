mod laravel_mail;
pub mod operations;
pub mod reconciliation_store;
pub(crate) mod resend_api;
mod resend_reconciliation;
pub mod resend_webhook;
pub(crate) mod workspace_resend_transport;

use laravel::Result;

use super::{delivery, public};

pub async fn dispatch() -> Result<()> {
    let mailer = laravel_mail::LaravelMailer;
    delivery::dispatch_with(&mailer).await?;
    public::dispatch_pending_confirmations_with(&mailer).await
}

pub async fn dispatch_monitored() -> Result<()> {
    super::operations::monitor_dispatch(&operations::PostgresOperations, dispatch(), || {
        laravel::now().timestamp().as_second()
    })
    .await
}

pub async fn deliver_one() -> Result<bool> {
    delivery::deliver_one_with(&laravel_mail::LaravelMailer).await
}

pub(crate) async fn request_subscription(
    workspace: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
    referral_code: Option<String>,
    input: public::Request,
) -> Result<()> {
    public::request(
        workspace,
        publication_id,
        referral_code,
        input,
        &laravel_mail::LaravelMailer,
    )
    .await
}

/// Reconciliation is only valid for messages sent through the configured Resend account.
pub async fn reconcile() -> Result<()> {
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
