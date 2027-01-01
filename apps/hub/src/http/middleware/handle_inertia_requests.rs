use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use laravel::session::Session;
use sha2::{Digest, Sha256};

use crate::models::User;
use crate::{features, workspaces::laravel_adapter};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user = request.user::<User>().await?;
        let account_name = user.as_ref().map(|user| user.name.clone()).unwrap_or_default();
        let account_avatar_url = user.as_ref().map(|user| gravatar_url(&user.email));
        let platform_admin = if let Some(user) = user.as_ref() {
            laravel::db::table("platform_administrators")
                .filter(laravel::db::col("user_id").eq(user.id))
                .value::<uuid::Uuid>("user_id")
                .await?
                .is_some()
        } else {
            false
        };
        let user_id = user.as_ref().map(|user| user.id);
        let route_workspace = request.route("workspace").and_then(|id| id.parse::<uuid::Uuid>().ok());
        let session = request.session().ok().cloned();
        Ok(props! {
            name => laravel::config().app.name.clone(),
            appVersion => env!("CARGO_PKG_VERSION"),
            accountName => account_name,
            accountAvatarUrl => account_avatar_url,
            // Read when the page renders: the handler may have just changed the open workspace.
            features => inertia::lazy(async move || shared_features(user_id, route_workspace, session.as_ref()).await),
            platformAdmin => platform_admin,
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

/// The features of the workspace the page shows, or none for a guest.
async fn shared_features(
    user: Option<uuid::Uuid>,
    route_workspace: Option<uuid::Uuid>,
    session: Option<&Session>,
) -> laravel::Result<Option<features::EnabledFeatures>> {
    let (Some(user), Some(session)) = (user, session) else {
        return Ok(None);
    };
    let workspace = match route_workspace {
        Some(workspace) => Some(workspace),
        None => laravel_adapter::active_workspace(&laravel_adapter::list(user).await?, session).map(|active| active.id),
    };
    features::enabled(workspace).await.map(Some)
}

fn gravatar_url(email: &str) -> String {
    let normalized_email = email.trim().to_lowercase();
    let hash = Sha256::digest(normalized_email.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();

    format!("https://gravatar.com/avatar/{hash}?d=404&s=64")
}
