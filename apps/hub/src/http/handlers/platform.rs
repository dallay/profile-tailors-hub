use super::workspaces::active_workspace;
use crate::newsletters::operations::OperationsReader;
use crate::{models::User, platform, workspaces::laravel_adapter};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    inertia::{self, props},
    routing::Params,
    session::Session,
};
use serde::Deserialize;

pub(crate) async fn signup(Json(input): Json<platform::Signup>) -> laravel::Result<Response> {
    platform::join(input).await?;
    Ok(Json(serde_json::json!({"accepted":true})).into_response())
}

pub(crate) async fn index(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Response> {
    let (waitlist, accounts, audit) = platform::dashboard(user.id).await?;
    let delivery_health = crate::newsletters::infrastructure::operations::PostgresOperations
        .delivery_health(laravel::now().timestamp().as_second())
        .await
        .ok();
    let spaces = laravel_adapter::list(user.id).await?;
    let active = active_workspace(&spaces, &session);
    Ok(inertia::render("PlatformAdmin",props!{waitlist=>waitlist,accounts=>accounts,audit=>audit,deliveryHealth=>delivery_health,activeWorkspace=>active,workspaces=>&spaces,csrfToken=>laravel::session::csrf_token()?}).into_response())
}
#[derive(Deserialize)]
pub(crate) struct Entry {
    id: uuid::Uuid,
}
#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Action {
    action: String,
}
pub(crate) async fn update(
    Authenticated(user): Authenticated<User>,
    Params(entry): Params<Entry>,
    Json(action): Json<Action>,
) -> laravel::Result<Response> {
    platform::change(user.id, entry.id, &action.action).await?;
    Ok(Json(serde_json::json!({})).into_response())
}
