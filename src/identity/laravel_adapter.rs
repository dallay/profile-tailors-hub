//! Laravel/PostgreSQL adapters for the enrollment use case.

use laravel::db;
use laravel::hash::PasswordHash;

use crate::models::User;
use crate::outbox::{self, DomainEvent};
use crate::workspaces::laravel_adapter::{accept_signup_invitation, provision_personal};

use super::application::{AccountRegistered, EnrollmentStore, Registration};
use super::domain::Enrollment;

pub(crate) struct LaravelEnrollmentStore;

impl DomainEvent for AccountRegistered {
    const KIND: &str = "identity.account_registered.v1";

    fn stream_id(&self) -> String {
        self.account_id.to_string()
    }
}

#[derive(Debug, thiserror::Error)]
#[error("Enrollment unavailable")]
struct EnrollmentUnavailable;

impl EnrollmentStore<PasswordHash> for LaravelEnrollmentStore {
    type Account = User;
    type Error = laravel::Error;

    async fn enroll(
        &self,
        registration: Registration<'_>,
        password_hash: PasswordHash,
    ) -> laravel::Result<Option<User>> {
        let enrolled = db::transaction(async |tx| {
            if registration.enrollment == Enrollment::Bootstrap {
                // A fixed namespace serializes competing first-owner operator commands.
                tx.query("SELECT pg_advisory_xact_lock(1940310627)")
                    .select_one()
                    .await?;
                if tx.query("SELECT id FROM users LIMIT 1").select_one().await?.is_some() {
                    return Err(laravel::Error::new(422, EnrollmentUnavailable));
                }
            }

            let now = laravel::now();
            let Some(user) = tx
                .query(
                    "INSERT INTO users (name, email, password, created_at, updated_at) \
                     VALUES ($1, $2, $3, $4, $5) ON CONFLICT (email) DO NOTHING RETURNING *",
                )
                .bind(registration.name)
                .bind(registration.email)
                .bind(password_hash.as_str())
                .bind(now.clone())
                .bind(now)
                .select_one_as::<User>()
                .await?
            else {
                return Err(laravel::Error::new(422, EnrollmentUnavailable));
            };

            if registration.enrollment == Enrollment::Invitation {
                let Some(token) = registration.invitation else {
                    return Err(laravel::Error::new(422, EnrollmentUnavailable));
                };
                if accept_signup_invitation(tx, user.id, registration.email, token)
                    .await?
                    .is_none()
                {
                    return Err(laravel::Error::new(422, EnrollmentUnavailable));
                }
            }

            let personal_workspace_id = provision_personal(tx, user.id).await?;
            outbox::enqueue(
                tx,
                &AccountRegistered {
                    account_id: user.id,
                    personal_workspace_id,
                },
            )
            .await?;
            Ok(user)
        })
        .await;

        match enrolled {
            Ok(user) => Ok(Some(user)),
            Err(error) if error.downcast_ref::<EnrollmentUnavailable>().is_some() => Ok(None),
            Err(error) => Err(error),
        }
    }
}
