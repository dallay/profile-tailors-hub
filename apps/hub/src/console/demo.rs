//! Optional synthetic data, never part of bootstrapping or production startup.

use laravel::config::app::Environment;
use laravel::config::database::{ConnectionConfig, Source};
use laravel::console::{Console, command};
use laravel::db;
use std::net::SocketAddrV4;

use crate::identity::application::{self, Registration};
use crate::identity::domain::Enrollment;
use crate::identity::laravel_adapter::LaravelEnrollmentStore;
use crate::workspaces::laravel_adapter as workspaces;

const OWNER: &str = "owner@example.test";
const MEMBER: &str = "member@example.test";
const TARGET_ERROR: &str = "Demo seed requires APP_ENV=local and loopback PostgreSQL database laravel_demo.";

fn is_demo_connection(config: &ConnectionConfig) -> bool {
    if config.read.is_some() || config.write.is_some() {
        return false;
    }
    let Source::Url(url) = &config.source else {
        return false;
    };
    let Some((credentials, host)) = url
        .strip_prefix("postgres://")
        .and_then(|url| url.strip_suffix("/laravel_demo"))
        .and_then(|url| url.split_once('@'))
    else {
        return false;
    };
    !credentials.contains(['/', '?', '#'])
        && host
            .parse::<SocketAddrV4>()
            .is_ok_and(|address| address.ip().is_loopback())
}

async fn enroll(name: &str, email: &str, password: &str, invitation: Option<&str>) -> laravel::Result<uuid::Uuid> {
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
        password.len(),
        async || laravel::hash::make(password).await,
    )
    .await?
    .map_err(|_| laravel::Error::msg("Could not create a demo account."))?;
    Ok(account.id)
}

#[command("demo:seed")]
async fn seed(console: &mut Console) -> laravel::Result<u8> {
    if laravel::config().app.env != Environment::Local {
        console.error(TARGET_ERROR);
        return Ok(1);
    }
    let connection = db::default_connection()?;
    if !is_demo_connection(connection.configuration()) {
        console.error(TARGET_ERROR);
        return Ok(1);
    }
    let password = connection
        .transaction(async |tx| {
            let database: Option<String> = tx.query("SELECT current_database()").scalar().await?;
            if database.as_deref() != Some("laravel_demo") {
                return Err(laravel::Error::msg(TARGET_ERROR));
            }
            // Serialize repeat invocations and refuse to modify any pre-existing accounts.
            tx.query("LOCK TABLE users IN SHARE ROW EXCLUSIVE MODE")
                .statement()
                .await?;
            let users = tx
                .query("SELECT email FROM users ORDER BY email LIMIT 3")
                .select()
                .await?
                .into_iter()
                .map(|row| row.try_get::<String>("email"))
                .collect::<Result<Vec<_>, _>>()?;
            if users == [MEMBER, OWNER] {
                return Ok(None);
            }
            if !users.is_empty() {
                return Err(laravel::Error::msg("Demo seed requires an empty demo database."));
            }
            let mut secret = [0_u8; 16];
            getrandom::fill(&mut secret).map_err(|_| laravel::Error::msg("Could not generate demo credentials."))?;
            let password = secret
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<Vec<_>>()
                .join("");

            // These nested commands use savepoints on the same connection. No mail is sent.
            let owner = enroll("Demo Owner", OWNER, &password, None).await?;
            let studio = workspaces::create(owner, "Demo studio").await?;
            let token = workspaces::issue(owner, studio, MEMBER.to_owned()).await?;
            enroll("Demo Member", MEMBER, &password, Some(&token)).await?;
            tx.query("UPDATE users SET email_verified_at = $1 WHERE email IN ($2, $3)")
                .bind(laravel::now())
                .bind(OWNER)
                .bind(MEMBER)
                .statement()
                .await?;
            Ok(Some(password))
        })
        .await?;

    if let Some(password) = password {
        console.success("Created Demo studio and two personal workspaces.");
        console.line(format!("Local logins: {OWNER} and {MEMBER}"));
        console.line(format!("Demo-only password (shown once): {password}"));
    } else {
        console.info("Demo accounts already exist. Nothing was changed.");
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_dedicated_loopback_postgres_url_is_accepted() {
        assert!(is_demo_connection(&ConnectionConfig::new(
            "postgres://postgres:dev@127.0.0.1:5433/laravel_demo"
        )));
        for url in [
            "postgres://postgres:dev@127.0.0.1:5433/laravel",
            "postgres://postgres:dev@prod.example:5432/laravel_demo",
            "postgres://postgres:dev@127.0.0.1:5433,prod.example:5432/laravel_demo",
            "postgres://postgres:dev@127.0.0.1:5433/laravel_demo?host=prod.example",
        ] {
            assert!(!is_demo_connection(&ConnectionConfig::new(url)));
        }
        let override_url =
            laravel::config::database::Endpoint::new("postgres://postgres:dev@prod.example/laravel_demo");
        let mut connection = ConnectionConfig::new("postgres://postgres:dev@127.0.0.1:5433/laravel_demo");
        connection.write = Some(override_url.clone());
        assert!(!is_demo_connection(&connection));
        connection.write = None;
        connection.read = Some(override_url);
        assert!(!is_demo_connection(&connection));
    }
}
