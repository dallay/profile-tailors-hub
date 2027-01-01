//! The local team every other seeder fills: an owner, a member and their shared studio, created
//! through registration and invitations like real accounts.

use laravel::config::app::Environment;
use laravel::config::database::Source;
use laravel::db::{self, col, seeder, values};
use std::net::{IpAddr, SocketAddr};

use crate::identity::application::{self, Registration};
use crate::identity::domain::Enrollment;
use crate::identity::laravel_adapter::LaravelEnrollmentStore;
use crate::workspaces::laravel_adapter as workspaces;

pub(crate) const OWNER: &str = "owner@example.test";
pub(crate) const MEMBER: &str = "member@example.test";
/// Local-only: `guard` refuses any database but a loopback one outside local and testing.
pub(crate) const PASSWORD: &str = "local-password";
pub(crate) const STUDIO: &str = "Seed studio";

/// The seeded people and the workspace they share.
pub(crate) struct Team {
    pub owner: uuid::Uuid,
    pub member: uuid::Uuid,
    pub studio: uuid::Uuid,
}

/// Seed data is fake by design, so it may only land in a local database on this machine.
fn guard() -> laravel::Result<()> {
    let refuse = || laravel::Error::msg("Seeders run only with APP_ENV=local or testing against a loopback database.");
    if !matches!(laravel::config().app.env, Environment::Local | Environment::Testing) {
        return Err(refuse());
    }
    let connection = db::default_connection()?;
    let config = connection.configuration();
    let Source::Url(url) = &config.source else {
        return Err(refuse());
    };
    if config.read.is_some() || config.write.is_some() || !is_loopback_url(url) {
        return Err(refuse());
    }
    Ok(())
}

fn is_loopback_url(url: &str) -> bool {
    let Some(rest) = url.split_once("://").map(|(_, rest)| rest) else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    if host.contains(',') || rest.contains("host=") {
        return false;
    }
    let ip = host
        .parse::<SocketAddr>()
        .map(|address| address.ip())
        .or_else(|_| host.trim_start_matches('[').trim_end_matches(']').parse::<IpAddr>());
    matches!(ip, Ok(ip) if ip.is_loopback()) || host == "localhost" || host.starts_with("localhost:")
}

async fn enroll(name: &str, email: &str, invitation: Option<&str>) -> laravel::Result<uuid::Uuid> {
    let account = application::register(
        &LaravelEnrollmentStore,
        Registration {
            name,
            email,
            enrollment: if invitation.is_some() {
                Enrollment::Invitation
            } else {
                Enrollment::Public
            },
            invitation,
        },
        PASSWORD.len(),
        async || laravel::hash::make(PASSWORD).await,
    )
    .await?
    .map_err(|error| laravel::Error::msg(format!("Could not register {email}: {error:?}")))?;
    Ok(account.id)
}

#[seeder]
pub async fn team() -> laravel::Result<()> {
    guard()?;
    if db::table("users").filter(col("email").eq(OWNER)).exists().await? {
        return Err(laravel::Error::msg(
            "The database is already seeded. Run `laravel migrate:fresh --seed` to start over.",
        ));
    }
    let owner = enroll("Olivia Owner", OWNER, None).await?;
    let studio = workspaces::create(owner, STUDIO).await?;
    let token = workspaces::issue(owner, studio, MEMBER.to_owned()).await?;
    enroll("Marco Member", MEMBER, Some(&token)).await?;
    db::table("users")
        .filter(col("email").is_in([OWNER, MEMBER]))
        .update(values! { email_verified_at: laravel::now() })
        .await?;
    Ok(())
}

/// The team `team` created, for the seeders that fill its workspace.
pub(crate) async fn find() -> laravel::Result<Team> {
    let user = async |email: &str| {
        db::table("users")
            .filter(col("email").eq(email))
            .value::<uuid::Uuid>("id")
            .await?
            .ok_or_else(|| laravel::Error::msg("Run the team seeder first."))
    };
    let owner = user(OWNER).await?;
    let member = user(MEMBER).await?;
    let studio = db::table("workspaces")
        .filter(col("name").eq(STUDIO))
        .value::<uuid::Uuid>("id")
        .await?
        .ok_or_else(|| laravel::Error::msg("Run the team seeder first."))?;
    Ok(Team { owner, member, studio })
}

#[cfg(test)]
mod tests {
    use super::is_loopback_url;

    #[test]
    fn only_a_loopback_database_url_is_accepted() {
        for url in [
            "postgres://postgres:dev@127.0.0.1:5433/profiletailors",
            "postgres://postgres:dev@localhost:5432/app",
            "postgres://postgres:dev@[::1]:5432/app",
            "postgres://postgres:dev@[::1]/app",
        ] {
            assert!(is_loopback_url(url), "{url}");
        }
        for url in [
            "postgres://postgres:dev@db.example:5432/app",
            "postgres://postgres:dev@127.0.0.1:5433,prod.example:5432/app",
            "postgres://postgres:dev@127.0.0.1:5433/app?host=prod.example",
        ] {
            assert!(!is_loopback_url(url), "{url}");
        }
    }
}
