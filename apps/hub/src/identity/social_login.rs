//! Sign-in through an identity provider for people who already have an account.

use laravel::auth::social::{self, Driver, Profile, Provider, Tokens};
use laravel::config::Config;
use laravel::config::social::{Credentials, Social};

use crate::config::services::Publishing;
use crate::models::User;

use super::domain::normalize_email;

pub(crate) const LINKEDIN: &str = "linkedin";

/// Providers in the order the login page shows them.
const PROVIDERS: [&str; 4] = ["google", LINKEDIN, "github", "microsoft"];

/// LinkedIn's "Sign In with LinkedIn using OpenID Connect" product.
pub(crate) struct LinkedIn;

impl Driver for LinkedIn {
    fn authorize_url(&self) -> String {
        "https://www.linkedin.com/oauth/v2/authorization".to_owned()
    }

    fn token_url(&self) -> String {
        "https://www.linkedin.com/oauth/v2/accessToken".to_owned()
    }

    fn scopes(&self) -> &[&str] {
        &["openid", "profile", "email"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        tokens.user_info("https://api.linkedin.com/v2/userinfo").await
    }
}

/// LinkedIn sign-in reuses the publishing app's client. `LINKEDIN_REDIRECT_URI` already points at
/// the publishing callback, so the login callback is set here instead of read from the env.
pub(crate) fn client(config: &Config, provider: &Provider) -> Option<Credentials> {
    if provider != LINKEDIN {
        return None;
    }
    let publishing = config.section::<Publishing>();
    Some(Credentials {
        client_id: publishing.client_id.clone()?,
        client_secret: publishing.secret.clone()?,
        redirect: Some(format!("/auth/{LINKEDIN}/callback")),
    })
}

pub(crate) fn configured(config: &Config) -> Vec<&'static str> {
    PROVIDERS
        .into_iter()
        .filter(|name| {
            let provider = Provider::from(*name);
            client(config, &provider).is_some()
                || (*name != LINKEDIN && config.section::<Social>().client(name).is_some())
        })
        .collect()
}

pub(crate) enum SignIn {
    Account(User),
    NoVerifiedEmail,
    NoAccount,
    UnverifiedAccount,
}

/// Matches the provider's verified address to an existing, verified account. Registration stays
/// invitation-only, so nobody is created here. An unverified local account is refused rather than
/// linked: whoever registered it may not own the address the provider just proved.
pub(crate) async fn find_account(profile: &social::User) -> laravel::Result<SignIn> {
    let Some(email) = profile.verified_email().map(normalize_email) else {
        return Ok(SignIn::NoVerifiedEmail);
    };
    let Some(user) = User::first_where(User::email.eq(&email)).await? else {
        return Ok(SignIn::NoAccount);
    };
    if user.email_verified_at.is_none() {
        return Ok(SignIn::UnverifiedAccount);
    }
    Ok(SignIn::Account(user))
}
