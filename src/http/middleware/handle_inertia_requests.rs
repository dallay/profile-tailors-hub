use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let account_name = request.user::<User>().await?.map(|user| user.name).unwrap_or_default();

        Ok(props! {
            name => laravel::config().app.name.clone(),
            accountName => account_name,
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
