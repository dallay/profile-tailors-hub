//! HTTP adapters for identity and session management.

use laravel::auth::{Auth, Authenticated, EmailVerification, MustVerifyEmail, Passwords};
use laravel::config::Section;
use laravel::hash::{self, Password};
use laravel::http::{IntoResponse, Response};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::routing::Params;
use laravel::validation::InvalidInput;
use serde::Deserialize;

use crate::identity::application::{self, Registration, RegistrationError};
use crate::identity::domain::{Enrollment, normalize_email, valid_password_length};
use crate::identity::laravel_adapter::LaravelEnrollmentStore;
use crate::identity::social_login;
use crate::models::User;

#[derive(Clone, Section)]
struct RegistrationConfig {
    #[env("REGISTRATION_OPEN", default = false)]
    open: bool,
}

fn registration_open() -> bool {
    laravel::config().section::<RegistrationConfig>().open
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct Login {
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct Register {
    #[validate(required)]
    name: String,
    #[validate(required, email)]
    email: String,
    #[validate(required, confirmed)]
    password: Password,
    invite_token: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct Forgot {
    #[validate(required, email)]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct Reset {
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    token: String,
    #[validate(required, confirmed)]
    password: Password,
}

#[derive(Deserialize)]
pub(crate) struct ResetParams {
    token: String,
}

#[laravel::query]
pub(crate) struct ResetQuery {
    email: Option<String>,
}

fn invalid(field: &str, message: &str) -> laravel::Error {
    InvalidInput::new().with(field, message).into()
}

fn private(response: Response) -> Response {
    response
        .with_header("cache-control", "no-store")
        .with_header("referrer-policy", "no-referrer")
}

#[laravel::auth::page(login)]
pub(crate) async fn show_login() -> Page {
    inertia::render(
        "Auth/Login",
        props! {
            registrationOpen => registration_open(),
            socialProviders => social_login::configured(&laravel::config()),
        },
    )
}

pub(crate) async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    let user = auth.attempt(&normalize_email(&form.email), &form.password).await?;
    if user.has_verified_email() {
        Ok(Redirect::intended(super::welcome::show, ()))
    } else {
        Ok(Redirect::to("/verify-email"))
    }
}

pub(crate) async fn show_register(auth: Auth<User>) -> laravel::Result<Response> {
    let user = auth.user().await?;
    Ok(private(
        inertia::render(
            "Auth/Register",
            props! {
                registrationOpen => registration_open(),
                authenticated => user.is_some(),
                verified => user.as_ref().is_some_and(MustVerifyEmail::has_verified_email),
                csrfToken => laravel::session::csrf_token()?,
            },
        )
        .into_response(),
    ))
}

pub(crate) async fn register(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<Register>,
) -> laravel::Result<Redirect> {
    let token = form.invite_token.as_deref().filter(|value| !value.is_empty());
    let Some(enrollment) = Enrollment::for_request(registration_open(), token.is_some()) else {
        return Err(invalid("invite_token", "Registration requires an invitation."));
    };

    let result = application::register(
        &LaravelEnrollmentStore,
        Registration {
            name: &form.name,
            email: &form.email,
            enrollment,
            invitation: token,
        },
        form.password.as_ref().len(),
        async || hash::make(&form.password).await,
    )
    .await?;
    let user = result.map_err(|error| match error {
        RegistrationError::InvalidName => invalid("name", "Enter a valid name."),
        RegistrationError::InvalidPassword => invalid("password", "Use a password of 12 to 72 bytes."),
        RegistrationError::Unavailable => invalid("email", "Could not create an account with those details."),
    })?;

    auth.login(&user).await?;
    // The account is committed and recoverable through the resend endpoint if queueing fails.
    let notice = if verification.send_link(&user).await.is_err() {
        tracing::warn!("Initial verification mail could not be queued");
        "Could not send the verification email. Please request a new link."
    } else {
        "Check your inbox for the verification link."
    };
    inertia::flash("status", notice)?;
    Ok(Redirect::to("/verify-email"))
}

#[laravel::auth::page(verification_notice)]
pub(crate) async fn verification_notice(Authenticated(user): Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::to("/workspaces").into_response();
    }
    private(inertia::render("Auth/VerifyEmail", props! { email => user.email }).into_response())
}

#[laravel::auth::page(verify_email)]
pub(crate) async fn verify_email(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    verification.verify().await?;
    Ok(Redirect::intended(super::welcome::show, ()))
}

pub(crate) async fn resend(
    Authenticated(user): Authenticated<User>,
    verification: EmailVerification<User>,
) -> laravel::Result<Redirect> {
    verification.send_link(&user).await?;
    inertia::flash("status", "Check your inbox for a new verification link.")?;
    Ok(Redirect::to("/verify-email"))
}

pub(crate) async fn logout(auth: Auth<User>, inertia: inertia::Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(Redirect::to("/login"))
}

pub(crate) async fn show_forgot() -> Response {
    private(inertia::render("Auth/ForgotPassword", props! {}).into_response())
}

pub(crate) async fn forgot(passwords: Passwords<User>, Valid(form): Valid<Forgot>) -> laravel::Result<Redirect> {
    if passwords.send_reset_link(&normalize_email(&form.email)).await.is_err() {
        // Keep both the response and user-facing message independent of account existence.
        tracing::warn!("Password reset mail could not be queued");
    }
    inertia::flash("status", "If that email has an account, a reset link will be sent.")?;
    Ok(Redirect::to("/forgot-password"))
}

#[laravel::auth::page(reset_password)]
pub(crate) async fn show_reset(Params(params): Params<ResetParams>, Query(query): Query<ResetQuery>) -> Response {
    private(
        inertia::render(
            "Auth/ResetPassword",
            props! { email => query.email, token => params.token },
        )
        .into_response(),
    )
}

pub(crate) async fn reset(passwords: Passwords<User>, Valid(form): Valid<Reset>) -> laravel::Result<Redirect> {
    if !valid_password_length(form.password.as_ref().len()) {
        return Err(invalid("password", "Use a password of 12 to 72 bytes."));
    }
    passwords
        .reset(&normalize_email(&form.email), &form.token, &form.password)
        .await?;
    inertia::flash("status", "Your password was reset.")?;
    Ok(Redirect::to("/login"))
}
