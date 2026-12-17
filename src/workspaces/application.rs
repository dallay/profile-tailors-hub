//! Query and transaction boundaries. Adapters keep database concerns outside the aggregate.

use super::domain::{Invitation, Workspace, WorkspaceError, WorkspaceEvent};

pub trait Clock {
    fn now(&self) -> i64;
}

#[allow(async_fn_in_trait)]
pub trait WorkspaceReader {
    type Error;

    async fn get(&self, workspace_id: u64) -> Result<Option<Workspace>, Self::Error>;
    async fn list_for_member(&self, actor: u64) -> Result<Vec<Workspace>, Self::Error>;
}

/// Implement on a single open transaction. Load with row locks; recheck all
/// policy preconditions before committing. State changes and outbox inserts
/// never commit independently. Archive transitions revoke pending invitations.
#[allow(async_fn_in_trait)]
pub trait WorkspaceTransaction {
    type Error;

    async fn lock_workspace(&mut self, workspace_id: u64) -> Result<Option<Workspace>, Self::Error>;
    async fn lock_invitation(
        &mut self,
        workspace_id: u64,
        invitation_id: u64,
    ) -> Result<Option<Invitation>, Self::Error>;
    async fn save_workspace(&mut self, workspace: &Workspace) -> Result<(), Self::Error>;
    async fn save_invitation(&mut self, invitation: &Invitation) -> Result<(), Self::Error>;
    async fn append_event(&mut self, event: WorkspaceEvent, occurred_at: i64) -> Result<(), Self::Error>;
}

#[derive(Debug)]
pub enum AccessError<E> {
    Storage(E),
    NotFound,
    Policy(WorkspaceError),
}

/// Never use a workspace identifier from the session without rechecking membership.
pub async fn resolve_active_workspace<R: WorkspaceReader>(
    reader: &R,
    actor: u64,
    requested: u64,
) -> Result<Workspace, AccessError<R::Error>> {
    let workspace = reader
        .get(requested)
        .await
        .map_err(AccessError::Storage)?
        .ok_or(AccessError::NotFound)?;
    if workspace.id() != requested {
        return Err(AccessError::NotFound);
    }
    workspace.can_switch(actor).map_err(AccessError::Policy)?;
    Ok(workspace)
}

pub async fn list_active_workspaces<R: WorkspaceReader>(reader: &R, actor: u64) -> Result<Vec<Workspace>, R::Error> {
    let mut workspaces = reader.list_for_member(actor).await?;
    workspaces.retain(|workspace| workspace.can_switch(actor).is_ok());
    Ok(workspaces)
}
