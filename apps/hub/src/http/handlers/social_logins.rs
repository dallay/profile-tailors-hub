//! Signing in through Google, LinkedIn, GitHub or Microsoft.

use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::inertia;
use laravel::prelude::*;
use laravel::routing::Params;

use crate::identity::social_login::{self, SignIn};
use crate::models::User;

fn pending(provider: Provider) -> social::PendingRedirect {
    let pending = social::provider(&provider);
    match social_login::client(&laravel::config(), &provider) {
        Some(credentials) => pending.client(credentials),
        None => pending,
    }
}

fn back_to_login(notice: &str) -> laravel::Result<Redirect> {
    inertia::flash("status", notice)?;
    Ok(Redirect::to("/login"))
}

/// Sends the visitor to the provider's consent screen.
pub(crate) async fn create(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    pending(provider).redirect()
}

/// Receives the provider's callback and signs in the matching account.
pub(crate) async fn store(Params(provider): Params<Provider>, auth: Auth<User>) -> laravel::Result<Redirect> {
    let profile = match pending(provider).user().await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(Redirect::to("/login")),
        Err(social::Error::InvalidState) => {
            return back_to_login("That sign-in link expired. Try again.");
        }
        Err(error) => return Err(error.into()),
    };

    let user = match social_login::find_account(&profile).await? {
        SignIn::Account(user) => user,
        SignIn::NoVerifiedEmail => {
            return back_to_login("Your provider didn't confirm an email address. Sign in with your password.");
        }
        SignIn::NoAccount => {
            return back_to_login(
                "No account uses that email. Registration is by invitation; sign in with your password if you have one.",
            );
        }
        SignIn::UnverifiedAccount => {
            return back_to_login("Verify your email with the link we sent before signing in with a provider.");
        }
    };

    auth.login(&user).await?;
    Ok(Redirect::intended(super::welcome::show, ()))
}
