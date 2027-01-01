use std::net::IpAddr;

use laravel::config::mail::MailerConfig;
use laravel::config::{Section, app::Environment};
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::services::ResendReconciliation;
use crate::http::middleware::{HandleInertiaRequests, example_middleware, security_headers};
use crate::models::User;
use crate::newsletters::infrastructure::workspace_resend_transport::WorkspaceResendTransport;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

#[derive(Clone, Section)]
struct TrustedProxyConfig {
    #[env("HUB_TRUSTED_PROXY_IPS")]
    ips: Option<String>,
}

/// A deployment supplies exact proxy addresses, never wildcard or subnet trust.
fn trusted_proxy_ips(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .map(|value| {
            let ip = value
                .parse::<IpAddr>()
                .expect("HUB_TRUSTED_PROXY_IPS requires exact IP addresses");
            assert!(
                !ip.is_unspecified() && !ip.is_multicast(),
                "Invalid trusted proxy address"
            );
            ip.to_string()
        })
        .collect()
}

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_config(|config, _| {
            // Correct the framework fallback without changing existing session/cache namespaces.
            if config.app.name == "Laravel" {
                config.app.name = "Profile Tailors".to_owned();
            }
            config
                .mail
                .add_mailer("workspace_resend", MailerConfig::custom("workspace_resend"));
        })
        .with_services(|app| {
            app.social().extend(crate::identity::social_login::LINKEDIN, |_| {
                crate::identity::social_login::LinkedIn
            });
            app.mail().extend("workspace_resend", async |app, _mailer| {
                let api_base_url = app.config().section::<ResendReconciliation>().api_base_url.clone();
                Ok(WorkspaceResendTransport::new(api_base_url))
            });
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_errors(|errors, _| {
            errors.dont_flash(["invite_token", "token"]);
        })
        .with_middleware(|middleware, config| {
            // The self-hosted ingress must supply its exact addresses. Never trust arbitrary
            // forwarded headers. Preserve local portless and Laravel Cloud defaults otherwise.
            if let Some(ips) = config
                .section::<TrustedProxyConfig>()
                .ips
                .as_deref()
                .filter(|v| !v.trim().is_empty())
            {
                middleware.trust_proxies(trusted_proxy_ips(ips));
            } else if config.app.env == Environment::Local {
                middleware.trust_proxies(["127.0.0.1", "::1"]);
            }
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware)
                    .append(security_headers);
            });
            middleware.api(|api| {
                api.append(security_headers);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
