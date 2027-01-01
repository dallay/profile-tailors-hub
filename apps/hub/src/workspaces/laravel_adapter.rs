use std::collections::BTreeMap;

use laravel::db::{self, Builder, FromRow, Transaction, col, values};
use laravel::http::StatusCode;
use laravel::session::Session;
use serde::Serialize;

use super::domain::{ARCHIVE_RETENTION_SECONDS, Role, Workspace, WorkspaceError, WorkspaceEvent};
use crate::outbox::{self, DomainEvent};

/// The session key of the workspace the reader has open.
pub(crate) const SELECTED: &str = "active_workspace_id";

#[derive(FromRow, Serialize)]
pub(crate) struct WorkspaceSummary {
    pub id: uuid::Uuid,
    pub name: String,
    pub role: String,
}

#[derive(FromRow, Serialize)]
pub(crate) struct ArchivedSummary {
    pub id: uuid::Uuid,
    pub name: String,
}

#[derive(FromRow)]
struct StoredWorkspace {
    id: uuid::Uuid,
    name: String,
    archived_at: Option<i64>,
    archived_by: Option<uuid::Uuid>,
    personal_user_id: Option<uuid::Uuid>,
}

#[derive(FromRow, Serialize)]
pub(crate) struct Member {
    pub user_id: uuid::Uuid,
    pub name: String,
    pub role: String,
}

#[derive(Serialize)]
struct RecordedWorkspaceChange {
    workspace_id: uuid::Uuid,
    action: &'static str,
}

impl DomainEvent for RecordedWorkspaceChange {
    const KIND: &str = "workspaces.changed.v1";
    fn stream_id(&self) -> String {
        format!("workspace:{}", self.workspace_id)
    }
}

async fn record(tx: &mut Transaction<'_>, id: uuid::Uuid, event: WorkspaceEvent) -> laravel::Result<()> {
    let action = match event {
        WorkspaceEvent::Created { .. } => "created",
        WorkspaceEvent::Renamed { .. } => "renamed",
        WorkspaceEvent::MemberRemoved { .. } => "member_removed",
        WorkspaceEvent::OwnershipTransferred { .. } => "ownership_transferred",
        WorkspaceEvent::MemberLeft { .. } => "member_left",
        WorkspaceEvent::Archived { .. } => "archived",
        WorkspaceEvent::Recovered { .. } => "recovered",
        WorkspaceEvent::Deleted { .. } => "deleted",
        WorkspaceEvent::InvitationIssued { .. } => "invitation_issued",
        WorkspaceEvent::InvitationAccepted { .. } => "invitation_accepted",
        WorkspaceEvent::InvitationRevoked { .. } => "invitation_revoked",
    };
    outbox::enqueue(
        tx,
        &RecordedWorkspaceChange {
            workspace_id: id,
            action,
        },
    )
    .await?;
    Ok(())
}

pub(crate) fn now() -> i64 {
    laravel::now().timestamp().as_second()
}

fn denial(error: WorkspaceError) -> laravel::Error {
    let status = match error {
        WorkspaceError::NotMember
        | WorkspaceError::Archived
        | WorkspaceError::RecoveryUnavailable
        | WorkspaceError::InvitationUnavailable => StatusCode::NOT_FOUND,
        WorkspaceError::NotOwner | WorkspaceError::ReauthenticationRequired => StatusCode::FORBIDDEN,
        WorkspaceError::InvalidName => StatusCode::UNPROCESSABLE_ENTITY,
        _ => StatusCode::CONFLICT,
    };
    laravel::abort(status.as_u16())
}

fn members(id: uuid::Uuid) -> Builder {
    db::table("workspace_memberships").filter(col("workspace_id").eq(id))
}

fn workspace(id: uuid::Uuid) -> Builder {
    db::table("workspaces").filter(col("id").eq(id))
}

fn role_label(role: Role) -> &'static str {
    match role {
        Role::Owner => "owner",
        Role::Member => "member",
    }
}

async fn load(id: uuid::Uuid, locked: bool) -> laravel::Result<(Workspace, bool, Vec<Member>)> {
    let mut query = workspace(id);
    if locked {
        query = query.lock_for_update();
    }
    let row = query
        .first::<StoredWorkspace>()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let people = members(id)
        .join("users", col("users.id").eq(col("workspace_memberships.user_id")))
        .select([
            col("user_id").into(),
            col("users.name").alias("name"),
            col("role").into(),
        ])
        .order_by(col("user_id").asc())
        .get::<Member>()
        .await?;
    let mut roles = BTreeMap::new();
    for person in &people {
        let role = match person.role.as_str() {
            "owner" => Role::Owner,
            "member" => Role::Member,
            _ => return Err(laravel::abort(500)),
        };
        roles.insert(person.user_id, role);
    }
    let domain = Workspace::restore(row.id, row.name, row.archived_at, row.archived_by, roles).map_err(denial)?;
    Ok((domain, row.personal_user_id.is_some(), people))
}

/// The workspace open in this session, or the first one when none is or it is gone.
pub(crate) fn active_workspace<'a>(spaces: &'a [WorkspaceSummary], session: &Session) -> Option<&'a WorkspaceSummary> {
    let selected = session.get::<uuid::Uuid>(SELECTED);
    spaces
        .iter()
        .find(|space| Some(space.id) == selected)
        .or_else(|| spaces.first())
}

pub(crate) async fn list(user: uuid::Uuid) -> laravel::Result<Vec<WorkspaceSummary>> {
    db::table("workspace_memberships")
        .join(
            "workspaces",
            col("workspaces.id").eq(col("workspace_memberships.workspace_id")),
        )
        .select([
            col("workspaces.id").alias("id"),
            col("workspaces.name").alias("name"),
            col("role").into(),
        ])
        .filter(col("user_id").eq(user) & col("archived_at").is_null())
        .order_by(col("workspaces.id").asc())
        .get()
        .await
}

pub(crate) async fn archived(user: uuid::Uuid) -> laravel::Result<Vec<ArchivedSummary>> {
    db::table("workspaces")
        .select(["id", "name"])
        .filter(col("archived_by").eq(user) & col("archived_at").gt(now().saturating_sub(ARCHIVE_RETENTION_SECONDS)))
        .order_by(col("id").desc())
        .get()
        .await
}

pub(crate) async fn settings(user: uuid::Uuid, id: uuid::Uuid) -> laravel::Result<(String, bool, bool, Vec<Member>)> {
    db::transaction(async move |_| {
        let (w, personal, people) = load(id, true).await?;
        w.can_switch(user).map_err(denial)?;
        let owner = w.role(user) == Some(Role::Owner);
        Ok((
            w.name().to_owned(),
            owner,
            personal,
            if owner { people } else { Vec::new() },
        ))
    })
    .await
}

pub(crate) async fn select(user: uuid::Uuid, id: uuid::Uuid) -> laravel::Result<()> {
    db::transaction(async move |_| {
        let (w, _, _) = load(id, true).await?;
        w.can_switch(user).map_err(denial)
    })
    .await
}

async fn insert(tx: &mut Transaction<'_>, user: uuid::Uuid, name: &str, personal: bool) -> laravel::Result<uuid::Uuid> {
    let timestamp = laravel::now().timestamp();
    let id = laravel::str::uuid7();
    let (_, event) = Workspace::create(id, name, user).map_err(denial)?;
    db::table("workspaces").insert(values! {id: id, name: name.trim(), personal_user_id: personal.then_some(user), created_at: timestamp, updated_at: timestamp}).await?;
    members(id)
        .insert(values! {workspace_id: id, user_id: user, role: "owner", created_at: timestamp, updated_at: timestamp})
        .await?;
    record(tx, id, event).await?;
    Ok(id)
}

pub(crate) async fn provision_personal(tx: &mut Transaction<'_>, user: uuid::Uuid) -> laravel::Result<uuid::Uuid> {
    // Wins exactly once when account verification races a retry.
    db::table("users")
        .filter(col("id").eq(user))
        .lock_for_update()
        .value::<uuid::Uuid>("id")
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    if let Some(id) = db::table("workspaces")
        .filter(col("personal_user_id").eq(user))
        .value::<uuid::Uuid>("id")
        .await?
    {
        return Ok(id);
    }
    insert(tx, user, "Personal workspace", true).await
}

pub(crate) async fn create(user: uuid::Uuid, name: &str) -> laravel::Result<uuid::Uuid> {
    db::transaction(async move |tx| insert(tx, user, name, false).await).await
}

pub(crate) enum Action<'a> {
    Rename(&'a str),
    Remove(uuid::Uuid),
    Transfer(uuid::Uuid),
    Leave,
    Restore,
    Delete(&'a str),
}

async fn persist(w: &Workspace, before: &BTreeMap<uuid::Uuid, Role>) -> laravel::Result<()> {
    let id = w.id();
    let timestamp = laravel::now().timestamp();
    workspace(id)
        .update(values! {
            name: w.name(), archived_at: w.archived_at(), archived_by: w.archived_by(), updated_at: timestamp,
        })
        .await?;
    for user in before.keys().filter(|user| !w.members().contains_key(user)) {
        members(id).filter(col("user_id").eq(*user)).delete().await?;
    }
    for (user, role) in w.members() {
        let label = role_label(*role);
        match before.get(user) {
            None => {
                members(id).insert(values! {workspace_id: id, user_id: *user, role: label, created_at: timestamp, updated_at: timestamp}).await?;
            }
            Some(old) if old != role => {
                members(id)
                    .filter(col("user_id").eq(*user))
                    .update(values! {role: label, updated_at: timestamp})
                    .await?;
            }
            _ => {}
        }
    }
    Ok(())
}

pub(crate) async fn change(user: uuid::Uuid, id: uuid::Uuid, action: Action<'_>) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        let (mut w, personal, _) = load(id, true).await?;
        if !matches!(action, Action::Restore) {
            w.can_switch(user).map_err(denial)?;
        }
        if personal && matches!(action, Action::Transfer(_)) {
            return Err(laravel::abort(403));
        }
        let before = w.members().clone();
        let event = match action {
            Action::Rename(name) => w.rename(user, name),
            Action::Remove(target) => w.remove(user, target),
            Action::Transfer(target) => w.transfer(user, target),
            Action::Leave => w.leave(user, now()),
            Action::Restore => w.recover(user, now()),
            Action::Delete(password) => {
                w.authorize_deletion(user, true).map_err(denial)?;
                let verified = if password.is_empty() || password.len() > laravel::hash::MAX_PASSWORD_BYTES {
                    false
                } else {
                    let stored = db::table("users")
                        .filter(col("id").eq(user))
                        .lock_for_update()
                        .value::<String>("password")
                        .await?;
                    match stored {
                        Some(hash) => laravel::hash::check(password, hash).await,
                        None => false,
                    }
                };
                w.authorize_deletion(user, verified)
            }
        }
        .map_err(denial)?;
        if matches!(event, WorkspaceEvent::Deleted { .. }) {
            workspace(id).delete().await?;
        } else {
            persist(&w, &before).await?;
        }
        if matches!(event, WorkspaceEvent::Archived { .. }) {
            invites(id)
                .filter(col("state").eq("pending"))
                .update(values! {state: "revoked"})
                .await?;
        }
        record(tx, id, event).await
    })
    .await
}

#[derive(FromRow)]
struct StoredInvite {
    id: uuid::Uuid,
    workspace_id: uuid::Uuid,
    email: String,
    expires_at: i64,
    state: String,
}

#[derive(FromRow, Serialize)]
pub(crate) struct InvitationSummary {
    pub id: uuid::Uuid,
    pub email: String,
    pub state: String,
    pub expires_at: i64,
}

fn invites(id: uuid::Uuid) -> Builder {
    db::table("workspace_invitations").filter(col("workspace_id").eq(id))
}

fn digest(token: &str) -> String {
    use sha2::{Digest, Sha256};
    encode_hex(&Sha256::digest(token.as_bytes()))
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        encoded.push(char::from(HEX[usize::from(byte >> 4)]));
        encoded.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    encoded
}

pub(crate) async fn invitations(user: uuid::Uuid, id: uuid::Uuid) -> laravel::Result<Vec<InvitationSummary>> {
    db::transaction(async move |_| {
        let (w, personal, _) = load(id, true).await?;
        w.can_switch(user).map_err(denial)?;
        if personal || w.role(user) != Some(Role::Owner) {
            return Ok(Vec::new());
        }
        invites(id)
            .select(["id", "email", "state", "expires_at"])
            .order_by(col("id").desc())
            .limit(50)
            .get()
            .await
    })
    .await
}

/// Return only once to the authenticated workspace owner. This proves an
/// invitation grant, not mailbox ownership; registration still verifies email.
pub(crate) async fn issue(user: uuid::Uuid, id: uuid::Uuid, email: String) -> laravel::Result<String> {
    db::transaction(async move |tx| {
        let (w, personal, _) = load(id, true).await?;
        w.can_switch(user).map_err(denial)?;
        if personal || w.role(user) != Some(Role::Owner) {
            return Err(laravel::abort(403));
        }
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(|_| laravel::abort(500))?;
        let token = encode_hex(&bytes);
        let now = now();
        let expiry = now + 24 * 60 * 60;
        let invite_id = laravel::str::uuid7();
        invites(id)
            .insert(values! {id: invite_id, workspace_id: id, email: email, digest: digest(&token), expires_at: expiry, state: "pending"}).await?;
        let (_, event) = w.invite(user, invite_id, expiry, now).map_err(denial)?;
        record(tx, id, event).await?;
        Ok(token)
    })
    .await
}

fn invitation(row: &StoredInvite) -> laravel::Result<super::domain::Invitation> {
    use super::domain::{Invitation, InvitationState};
    let state = match row.state.as_str() {
        "pending" => InvitationState::Pending,
        "accepted" => InvitationState::Accepted,
        "revoked" => InvitationState::Revoked,
        _ => return Err(laravel::abort(500)),
    };
    Ok(Invitation {
        id: row.id,
        workspace_id: row.workspace_id,
        expires_at: row.expires_at,
        state,
    })
}

pub(crate) async fn revoke(user: uuid::Uuid, id: uuid::Uuid, invite: uuid::Uuid) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        let (w, _, _) = load(id, true).await?;
        w.can_switch(user).map_err(denial)?;
        let query = invites(id).filter(col("id").eq(invite));
        let row = query
            .first::<StoredInvite>()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        let event = w.revoke_invitation(&mut invitation(&row)?, user).map_err(denial)?;
        query.update(values! {state: "revoked"}).await?;
        record(tx, id, event).await
    })
    .await
}

pub(crate) async fn accept_signup_invitation(
    tx: &mut Transaction<'_>,
    user_id: uuid::Uuid,
    normalized_email: &str,
    raw_token: &str,
) -> laravel::Result<Option<uuid::Uuid>> {
    if raw_token.len() != 64 || !raw_token.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Ok(None);
    }
    let hash = digest(raw_token);
    let id = db::table("workspace_invitations")
        .filter(col("digest").eq(&hash))
        .value::<uuid::Uuid>("workspace_id")
        .await?;
    let Some(id) = id else {
        return Ok(None);
    };
    // Lock aggregate before re-reading the invitation: same order as revoke/archive.
    let loaded = load(id, true).await;
    let (mut w, personal, _) = match loaded {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    if personal || w.archived_at().is_some() {
        return Ok(None);
    }
    let query = invites(id).filter(col("digest").eq(&hash));
    let Some(row) = query.first::<StoredInvite>().await? else {
        return Ok(None);
    };
    if row.email != normalized_email {
        return Ok(None);
    }
    let before = w.members().clone();
    let Ok(event) = w.accept_invitation(&mut invitation(&row)?, user_id, now()) else {
        return Ok(None);
    };
    persist(&w, &before).await?;
    query.update(values! {state: "accepted"}).await?;
    record(tx, id, event).await?;
    Ok(Some(id))
}

/// Bounded retention job; recheck every candidate under its aggregate lock.
pub(crate) async fn purge_expired() -> laravel::Result<u64> {
    let ids = db::table("workspaces")
        .filter(col("archived_at").le(now().saturating_sub(ARCHIVE_RETENTION_SECONDS)))
        .order_by(col("archived_at").asc())
        .limit(100)
        .pluck::<uuid::Uuid>("id")
        .await?;
    let mut purged = 0;
    for id in ids {
        let deleted = db::transaction(async move |tx| {
            if workspace(id)
                .lock_for_update()
                .value::<uuid::Uuid>("id")
                .await?
                .is_none()
            {
                return Ok(false);
            }
            let (w, _, _) = load(id, false).await?;
            if !w.can_purge(now()) {
                return Ok(false);
            }
            workspace(id).delete().await?;
            record(tx, id, WorkspaceEvent::Deleted { workspace_id: id }).await?;
            Ok(true)
        })
        .await?;
        purged += u64::from(deleted);
    }
    Ok(purged)
}
