//! Safe first-owner bootstrapping for deployments with invite-only registration.

use laravel::console::{Console, command};
use laravel::validation::Validate;

use crate::identity::application::{self, Registration};
use crate::identity::domain::{Enrollment, valid_password_length};
use crate::identity::laravel_adapter::LaravelEnrollmentStore;
use crate::models::User;

#[derive(Validate)]
struct BootstrapEmail {
    #[validate(required, email)]
    email: String,
}

#[command("identity:bootstrap")]
pub async fn bootstrap(console: &mut Console) -> laravel::Result<u8> {
    if User::query().count().await? > 0 {
        console.info("An account already exists. Skipping owner bootstrap.");
        return Ok(0);
    }

    let name = console.ask("Owner name").required(true).await?;
    let email = console.ask("Owner email").required(true).await?;
    let input = BootstrapEmail {
        email: email.trim().to_owned(),
    };
    if input.validate().await.is_err() {
        console.error("Enter a valid email address.");
        return Ok(1);
    }
    let password = console.password("Owner password").required(true).await?;
    if !valid_password_length(password.len()) {
        console.error("Use a password of 12 to 72 bytes.");
        return Ok(1);
    }
    let confirm = console.password("Confirm password").required(true).await?;
    if password != confirm {
        console.error("Passwords do not match.");
        return Ok(1);
    }
    let account = application::register(
        &LaravelEnrollmentStore,
        Registration {
            name: &name,
            email: &input.email,
            enrollment: Enrollment::Bootstrap,
            invitation: None,
        },
        password.len(),
        async || laravel::hash::make(&password).await,
    )
    .await?;
    if account.is_err() {
        console.error("Could not bootstrap an account. Bootstrap only works before the first account exists.");
        return Ok(1);
    }
    console.success("Owner created. Sign in, then request the verification email.");
    Ok(0)
}
