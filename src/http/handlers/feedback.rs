use super::workspaces::SELECTED;
use crate::{config::services::Margindrop, models::User, workspaces::laravel_adapter};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Response},
    inertia::{self, props},
    routing::Params,
    session::Session,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Scope {
    workspace: u64,
}
pub(crate) async fn index(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    session: Session,
) -> laravel::Result<Response> {
    let spaces = laravel_adapter::list(user.id).await?;
    let active = spaces
        .iter()
        .find(|s| s.id == scope.workspace)
        .ok_or_else(|| laravel::abort(404))?;
    session.put(SELECTED, scope.workspace);
    let config = laravel::config();
    let address = config
        .section::<Margindrop>()
        .app_url
        .as_deref()
        .and_then(|value| url::Url::parse(value).ok())
        .filter(|url| {
            url.scheme() == "https" && url.username().is_empty() && url.password().is_none() && url.host_str().is_some()
        })
        .map(|url| url.to_string());
    Ok(inertia::render("Feedback",props!{activeWorkspace=>active,workspaces=>&spaces,accountName=>user.name,csrfToken=>laravel::session::csrf_token()?,margindropUrl=>address}).into_response())
}
