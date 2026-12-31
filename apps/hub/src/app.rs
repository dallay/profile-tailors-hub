use laravel::config::app::Environment;
use laravel::config::mail::MailerConfig;
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::services::ResendReconciliation;
use crate::http::middleware::{HandleInertiaRequests, example_middleware, security_headers};
use crate::models::User;
use crate::newsletters::infrastructure::workspace_resend_transport::WorkspaceResendTransport;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_config(|config, _| {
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
            // Local HTTPS goes through portless on this machine (infra/README.md). Production keeps
            // the framework default, which on Laravel Cloud already trusts the platform proxy.
            if config.app.env == Environment::Local {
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
