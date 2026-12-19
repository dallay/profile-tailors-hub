use laravel::auth::Authenticated;
use laravel::http::{IntoResponse, Response};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::session::Session;

use crate::models::User;
use crate::workspaces::{laravel_adapter, read_model};

use super::workspaces::{SELECTED, active_workspace};

#[laravel::auth::page(home)]
pub(crate) async fn show(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Response> {
    let spaces = laravel_adapter::list(user.id).await?;
    let Some(active) = active_workspace(&spaces, &session) else {
        return Ok(Redirect::to("/workspaces").into_response());
    };

    let Some(overview) = read_model::overview(active.id, user.id).await? else {
        session.forget(SELECTED);
        return Ok(Redirect::to("/workspaces").into_response());
    };
    session.put(SELECTED, active.id);
    let platform_admin = laravel::db::table("platform_administrators")
        .filter(laravel::db::col("user_id").eq(user.id))
        .value::<u64>("user_id")
        .await?
        .is_some();
    Ok(inertia::render(
        "Dashboard",
        props! {
            laravelVersion => laravel::VERSION,
            activeWorkspace => active,
            tourAccountId => user.id.to_string(),
            overview => overview,
            workspaces => &spaces,
            platformAdmin => platform_admin,
            csrfToken => laravel::session::csrf_token()?,
        },
    )
    .into_response())
}
