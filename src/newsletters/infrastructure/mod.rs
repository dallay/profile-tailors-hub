mod laravel_mail;
pub(crate) mod resend_webhook;

use laravel::Result;

use super::{delivery, public};

pub async fn dispatch() -> Result<()> {
    delivery::dispatch_with(&laravel_mail::LaravelMailer).await
}

pub async fn deliver_one() -> Result<bool> {
    delivery::deliver_one_with(&laravel_mail::LaravelMailer).await
}

pub(crate) async fn request_subscription(workspace: u64, input: public::Request) -> Result<()> {
    public::request(workspace, input, &laravel_mail::LaravelMailer).await
}
