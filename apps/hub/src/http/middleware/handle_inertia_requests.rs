use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user = request.user::<User>().await?;
        let account_name = user.as_ref().map(|user| user.name.clone()).unwrap_or_default();
        let platform_admin = if let Some(user) = user.as_ref() {
            laravel::db::table("platform_administrators")
                .filter(laravel::db::col("user_id").eq(user.id))
                .value::<uuid::Uuid>("user_id")
                .await?
                .is_some()
        } else {
            false
        };
        Ok(props! {
            name => laravel::config().app.name.clone(),
            accountName => account_name,
            platformAdmin => platform_admin,
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
