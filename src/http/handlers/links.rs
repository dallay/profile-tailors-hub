use super::workspaces::SELECTED;
use crate::{config::services::Links, models::User, workspaces::laravel_adapter};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    inertia::{self, props},
    routing::Params,
    session::Session,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Scope {
    workspace: u64,
}
#[derive(Deserialize)]
pub(crate) struct Item {
    workspace: u64,
    link: u64,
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
    let links = crate::links::list(scope.workspace, user.id).await?;
    session.put(SELECTED, scope.workspace);
    let config = laravel::config();
    let public_url = config.section::<Links>().public_url.clone();
    Ok(inertia::render("Links",props! {activeWorkspace=>active,workspaces=>&spaces,accountName=>user.name,csrfToken=>laravel::session::csrf_token()?,links=>links,publicUrl=>public_url}).into_response())
}
pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Json(input): Json<crate::links::Input>,
) -> laravel::Result<Response> {
    crate::links::save(scope.workspace, user.id, None, input).await?;
    Ok(Json(serde_json::json!({})).into_response())
}
pub(crate) async fn update(
    Authenticated(user): Authenticated<User>,
    Params(item): Params<Item>,
    Json(input): Json<crate::links::Input>,
) -> laravel::Result<Response> {
    crate::links::save(item.workspace, user.id, Some(item.link), input).await?;
    Ok(Json(serde_json::json!({})).into_response())
}
