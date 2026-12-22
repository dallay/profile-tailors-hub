//! Enrollment use case and its persistence port.

use serde::Serialize;

use super::domain::{Enrollment, normalize_email, valid_password_length};

pub(crate) struct Registration<'a> {
    pub name: &'a str,
    pub email: &'a str,
    pub enrollment: Enrollment,
    pub invitation: Option<&'a str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RegistrationError {
    InvalidName,
    InvalidPassword,
    Unavailable,
}

#[derive(Serialize)]
pub(crate) struct AccountRegistered {
    pub account_id: uuid::Uuid,
    pub personal_workspace_id: uuid::Uuid,
}

pub(crate) trait EnrollmentStore<PasswordHash> {
    type Account;
    type Error;

    /// Commit the account, membership, default workspace and outbox records together.
    /// A duplicate account or invalid invitation returns None without a partial enrollment.
    async fn enroll(
        &self,
        registration: Registration<'_>,
        password_hash: PasswordHash,
    ) -> Result<Option<Self::Account>, Self::Error>;
}

pub(crate) async fn register<S, H, PasswordHash>(
    store: &S,
    registration: Registration<'_>,
    password_bytes: usize,
    hash: H,
) -> Result<Result<S::Account, RegistrationError>, S::Error>
where
    H: AsyncFnOnce() -> Result<PasswordHash, S::Error>,
    S: EnrollmentStore<PasswordHash>,
{
    let name = registration.name.trim();
    if name.is_empty() || name.chars().count() > 100 || name.chars().any(char::is_control) {
        return Ok(Err(RegistrationError::InvalidName));
    }
    if !valid_password_length(password_bytes) {
        return Ok(Err(RegistrationError::InvalidPassword));
    }
    let email = normalize_email(registration.email);
    let account = store
        .enroll(
            Registration {
                name,
                email: &email,
                ..registration
            },
            hash().await?,
        )
        .await?;
    Ok(account.ok_or(RegistrationError::Unavailable))
}
