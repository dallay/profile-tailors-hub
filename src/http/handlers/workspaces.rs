use laravel::auth::Authenticated;
use laravel::http::{IntoResponse, Json, Response};
use laravel::inertia::{self, props};
use laravel::routing::Params;
use laravel::session::Session;
use serde::Deserialize;

use crate::models::User;
use crate::workspaces::laravel_adapter::{self as adapter, Action};

pub(super) const SELECTED: &str = "active_workspace_id";

#[derive(Deserialize)]
pub(crate) struct WorkspaceParams {
    workspace: u64,
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct CreateForm {
    name: String,
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct ActionForm {
    action: String,
    name: Option<String>,
    member_id: Option<u64>,
    password: Option<String>,
    invitation_id: Option<u64>,
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct IssueForm {
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct AcceptForm {
    token: String,
}

fn require_verified(user: &User) -> laravel::Result<()> {
    user.email_verified_at
        .is_some()
        .then_some(())
        .ok_or_else(|| laravel::abort(403))
}

pub(super) fn active_workspace<'a>(
    spaces: &'a [adapter::WorkspaceSummary],
    session: &Session,
) -> Option<&'a adapter::WorkspaceSummary> {
    let selected = session.get::<u64>(SELECTED);
    spaces
        .iter()
        .find(|space| Some(space.id) == selected)
        .or_else(|| spaces.first())
}

pub(crate) async fn index(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Response> {
    require_verified(&user)?;
    let spaces = adapter::list(user.id).await?;
    let active = active_workspace(&spaces, &session);
    Ok(inertia::render(
        "Workspaces/Index",
        props! {
            workspaces => &spaces,
            activeWorkspace => active,
            accountName => user.name,
            csrfToken => laravel::session::csrf_token()?,
        },
    )
    .into_response())
}

pub(crate) async fn archived(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Response> {
    require_verified(&user)?;
    let archived = adapter::archived(user.id).await?;
    let spaces = adapter::list(user.id).await?;
    let active = active_workspace(&spaces, &session);
    Ok(inertia::render(
        "Workspaces/Archived",
        props! {
            archivedWorkspaces => archived,
            workspaces => &spaces,
            activeWorkspace => active,
            accountName => user.name,
            csrfToken => laravel::session::csrf_token()?,
        },
    )
    .into_response())
}

pub(crate) async fn settings(
    Authenticated(user): Authenticated<User>,
    Params(params): Params<WorkspaceParams>,
    session: Session,
) -> laravel::Result<Response> {
    require_verified(&user)?;
    let id = params.workspace;
    let (name, owner, personal, members) = adapter::settings(user.id, id).await?;
    let invitations = if owner && !personal {
        adapter::invitations(user.id, id).await?
    } else {
        Vec::new()
    };
    let spaces = adapter::list(user.id).await?;
    let active = active_workspace(&spaces, &session);
    Ok(inertia::render("Workspaces/Settings", props! {
        workspaces => &spaces,
        activeWorkspace => active,
        accountName => user.name,
        workspace => serde_json::json!({"id": id, "name": name, "owner": owner, "personal": personal, "actor": user.id, "members": members, "invitations": invitations}),
        csrfToken => laravel::session::csrf_token()?,
    }).into_response())
}

pub(crate) async fn create(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Json(form): Json<CreateForm>,
) -> laravel::Result<Response> {
    require_verified(&user)?;
    let workspace = adapter::create(user.id, &form.name).await?;
    session.put(SELECTED, workspace);
    Ok(next(workspace))
}

pub(crate) async fn select(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Params(params): Params<WorkspaceParams>,
) -> laravel::Result<Response> {
    require_verified(&user)?;
    adapter::select(user.id, params.workspace).await?;
    session.put(SELECTED, params.workspace);
    Ok(next(params.workspace))
}

pub(crate) async fn update(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Params(params): Params<WorkspaceParams>,
    Json(form): Json<ActionForm>,
) -> laravel::Result<Response> {
    require_verified(&user)?;
    let id = params.workspace;
    let required = || laravel::abort(422);
    let action = match form.action.as_str() {
        "rename" => Action::Rename(form.name.as_deref().ok_or_else(required)?),
        "remove" => Action::Remove(form.member_id.ok_or_else(required)?),
        "transfer" => Action::Transfer(form.member_id.ok_or_else(required)?),
        "leave" => Action::Leave,
        "restore" => Action::Restore,
        "delete" => Action::Delete(form.password.as_deref().ok_or_else(required)?),
        "revoke" => {
            adapter::revoke(user.id, id, form.invitation_id.ok_or_else(required)?).await?;
            return Ok(next(id));
        }
        _ => return Err(laravel::abort(422)),
    };
    let leaving = matches!(action, Action::Leave | Action::Delete(_));
    adapter::change(user.id, id, action).await?;
    if leaving {
        if session.get::<u64>(SELECTED) == Some(id) {
            session.forget(SELECTED);
        }
        return Ok(Json(serde_json::json!({"next": "/workspaces"})).into_response());
    }
    Ok(next(id))
}

pub(crate) async fn issue(
    Authenticated(user): Authenticated<User>,
    Params(params): Params<WorkspaceParams>,
    Json(form): Json<IssueForm>,
) -> laravel::Result<Response> {
    require_verified(&user)?;
    let email = form.email.trim().to_ascii_lowercase();
    let Some((local, host)) = email.split_once('@') else {
        return Err(laravel::abort(422));
    };
    if email.len() > 254
        || !email.is_ascii()
        || local.is_empty()
        || host.is_empty()
        || !host.contains('.')
        || host.contains('@')
        || email.bytes().any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
    {
        return Err(laravel::abort(422));
    }
    let token = adapter::issue(user.id, params.workspace, email).await?;
    Ok(Json(serde_json::json!({"path": format!("/register#invite={token}")}))
        .into_response()
        .with_header("cache-control", "no-store"))
}

pub(crate) async fn accept(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Json(form): Json<AcceptForm>,
) -> laravel::Result<Response> {
    require_verified(&user)?;
    let email = user.email.trim().to_ascii_lowercase();
    let id = laravel::db::transaction(async move |tx| {
        adapter::accept_signup_invitation(tx, user.id, &email, &form.token).await
    })
    .await?
    .ok_or_else(|| laravel::abort(404))?;
    session.put(SELECTED, id);
    Ok(next(id))
}

fn next(id: u64) -> Response {
    Json(serde_json::json!({"next": format!("/workspaces/{id}")})).into_response()
}
