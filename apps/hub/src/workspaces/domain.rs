//! Workspace policies independent of Laravel and storage.

use std::{collections::BTreeMap, fmt};

pub const ARCHIVE_RETENTION_SECONDS: i64 = 30 * 24 * 60 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Owner,
    Member,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceError {
    InvalidName,
    InvalidState,
    Archived,
    NotMember,
    NotOwner,
    LastOwner,
    AlreadyMember,
    InvitationUnavailable,
    HasOtherMembers,
    ReauthenticationRequired,
    RecoveryUnavailable,
}

impl fmt::Display for WorkspaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for WorkspaceError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceEvent {
    Created {
        workspace_id: u64,
        owner_id: u64,
    },
    Renamed {
        workspace_id: u64,
    },
    MemberRemoved {
        workspace_id: u64,
        user_id: u64,
    },
    OwnershipTransferred {
        workspace_id: u64,
        former_owner_id: u64,
        owner_id: u64,
    },
    MemberLeft {
        workspace_id: u64,
        user_id: u64,
    },
    Archived {
        workspace_id: u64,
        former_owner_id: u64,
    },
    Recovered {
        workspace_id: u64,
        owner_id: u64,
    },
    Deleted {
        workspace_id: u64,
    },
    InvitationIssued {
        workspace_id: u64,
        invitation_id: u64,
    },
    InvitationAccepted {
        workspace_id: u64,
        invitation_id: u64,
        user_id: u64,
    },
    InvitationRevoked {
        workspace_id: u64,
        invitation_id: u64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvitationState {
    Pending,
    Accepted,
    Revoked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invitation {
    pub id: u64,
    pub workspace_id: u64,
    pub expires_at: i64,
    pub state: InvitationState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    id: u64,
    name: String,
    archived_at: Option<i64>,
    archived_by: Option<u64>,
    members: BTreeMap<u64, Role>,
}

impl Workspace {
    pub fn create(id: u64, name: &str, owner: u64) -> Result<(Self, WorkspaceEvent), WorkspaceError> {
        let w = Self::restore(
            id,
            name.trim().into(),
            None,
            None,
            BTreeMap::from([(owner, Role::Owner)]),
        )?;
        Ok((
            w,
            WorkspaceEvent::Created {
                workspace_id: id,
                owner_id: owner,
            },
        ))
    }

    /// Hydrate previously persisted state. Contradictory tenant data is rejected.
    pub fn restore(
        id: u64,
        name: String,
        archived_at: Option<i64>,
        archived_by: Option<u64>,
        members: BTreeMap<u64, Role>,
    ) -> Result<Self, WorkspaceError> {
        let valid = match (archived_at, archived_by) {
            (None, None) => members.values().filter(|role| **role == Role::Owner).count() == 1,
            (Some(at), Some(by)) => at >= 0 && by != 0 && members.is_empty(),
            _ => false,
        };
        if !valid || id == 0 || members.contains_key(&0) {
            return Err(WorkspaceError::InvalidState);
        }
        Self::validate_name(&name)?;
        Ok(Self {
            id,
            name,
            archived_at,
            archived_by,
            members,
        })
    }

    pub const fn id(&self) -> u64 {
        self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub const fn archived_at(&self) -> Option<i64> {
        self.archived_at
    }
    pub const fn archived_by(&self) -> Option<u64> {
        self.archived_by
    }
    pub fn members(&self) -> &BTreeMap<u64, Role> {
        &self.members
    }
    pub fn role(&self, user: u64) -> Option<Role> {
        self.members.get(&user).copied()
    }
    pub fn can_switch(&self, actor: u64) -> Result<(), WorkspaceError> {
        self.require_active()?;
        self.role(actor).map(|_| ()).ok_or(WorkspaceError::NotMember)
    }
    pub fn rename(&mut self, actor: u64, name: &str) -> Result<WorkspaceEvent, WorkspaceError> {
        self.require_owner(actor)?;
        let name = name.trim();
        Self::validate_name(name)?;
        name.clone_into(&mut self.name);
        Ok(WorkspaceEvent::Renamed { workspace_id: self.id })
    }
    pub fn remove(&mut self, actor: u64, target: u64) -> Result<WorkspaceEvent, WorkspaceError> {
        self.require_owner(actor)?;
        match self.role(target) {
            None => return Err(WorkspaceError::NotMember),
            Some(Role::Owner) => return Err(WorkspaceError::LastOwner),
            Some(Role::Member) => {}
        }
        self.members.remove(&target);
        Ok(WorkspaceEvent::MemberRemoved {
            workspace_id: self.id,
            user_id: target,
        })
    }
    pub fn transfer(&mut self, actor: u64, target: u64) -> Result<WorkspaceEvent, WorkspaceError> {
        self.require_owner(actor)?;
        if self.role(target) != Some(Role::Member) {
            return Err(WorkspaceError::NotMember);
        }
        self.members.insert(actor, Role::Member);
        self.members.insert(target, Role::Owner);
        Ok(WorkspaceEvent::OwnershipTransferred {
            workspace_id: self.id,
            former_owner_id: actor,
            owner_id: target,
        })
    }
    pub fn leave(&mut self, actor: u64, now: i64) -> Result<WorkspaceEvent, WorkspaceError> {
        self.can_switch(actor)?;
        let owner = self.role(actor) == Some(Role::Owner);
        if owner && self.members.len() != 1 {
            return Err(WorkspaceError::LastOwner);
        }
        if owner && now < 0 {
            return Err(WorkspaceError::InvalidState);
        }
        self.members.remove(&actor);
        if owner {
            self.archived_at = Some(now);
            self.archived_by = Some(actor);
            return Ok(WorkspaceEvent::Archived {
                workspace_id: self.id,
                former_owner_id: actor,
            });
        }
        Ok(WorkspaceEvent::MemberLeft {
            workspace_id: self.id,
            user_id: actor,
        })
    }
    pub fn recover(&mut self, actor: u64, now: i64) -> Result<WorkspaceEvent, WorkspaceError> {
        if self.archived_by != Some(actor)
            || !self.members.is_empty()
            || !self
                .archived_at
                .is_some_and(|at| now >= at && now < at.saturating_add(ARCHIVE_RETENTION_SECONDS))
        {
            return Err(WorkspaceError::RecoveryUnavailable);
        }
        self.archived_at = None;
        self.archived_by = None;
        self.members.insert(actor, Role::Owner);
        Ok(WorkspaceEvent::Recovered {
            workspace_id: self.id,
            owner_id: actor,
        })
    }
    pub fn can_purge(&self, now: i64) -> bool {
        self.members.is_empty()
            && self.archived_at.is_some_and(|at| {
                at.checked_add(ARCHIVE_RETENTION_SECONDS)
                    .is_some_and(|deadline| now >= deadline)
            })
    }
    /// The caller verifies the password for the current actor, never trusts a request boolean.
    pub fn authorize_deletion(&self, actor: u64, reauthenticated: bool) -> Result<WorkspaceEvent, WorkspaceError> {
        self.require_owner(actor)?;
        if self.members.len() != 1 {
            return Err(WorkspaceError::HasOtherMembers);
        }
        if !reauthenticated {
            return Err(WorkspaceError::ReauthenticationRequired);
        }
        Ok(WorkspaceEvent::Deleted { workspace_id: self.id })
    }
    pub fn invite(
        &self,
        actor: u64,
        id: u64,
        expires_at: i64,
        now: i64,
    ) -> Result<(Invitation, WorkspaceEvent), WorkspaceError> {
        self.require_owner(actor)?;
        if id == 0 || now < 0 || expires_at <= now {
            return Err(WorkspaceError::InvitationUnavailable);
        }
        Ok((
            Invitation {
                id,
                workspace_id: self.id,
                expires_at,
                state: InvitationState::Pending,
            },
            WorkspaceEvent::InvitationIssued {
                workspace_id: self.id,
                invitation_id: id,
            },
        ))
    }
    /// Caller must authenticate the recipient email and validate the invite secret.
    pub fn accept_invitation(
        &mut self,
        invitation: &mut Invitation,
        actor: u64,
        now: i64,
    ) -> Result<WorkspaceEvent, WorkspaceError> {
        self.require_active()?;
        if actor == 0
            || invitation.id == 0
            || now < 0
            || invitation.workspace_id != self.id
            || invitation.state != InvitationState::Pending
            || now >= invitation.expires_at
        {
            return Err(WorkspaceError::InvitationUnavailable);
        }
        if self.members.contains_key(&actor) {
            return Err(WorkspaceError::AlreadyMember);
        }
        self.members.insert(actor, Role::Member);
        invitation.state = InvitationState::Accepted;
        Ok(WorkspaceEvent::InvitationAccepted {
            workspace_id: self.id,
            invitation_id: invitation.id,
            user_id: actor,
        })
    }
    pub fn revoke_invitation(&self, invitation: &mut Invitation, actor: u64) -> Result<WorkspaceEvent, WorkspaceError> {
        self.require_owner(actor)?;
        if invitation.workspace_id != self.id || invitation.state != InvitationState::Pending {
            return Err(WorkspaceError::InvitationUnavailable);
        }
        invitation.state = InvitationState::Revoked;
        Ok(WorkspaceEvent::InvitationRevoked {
            workspace_id: self.id,
            invitation_id: invitation.id,
        })
    }
    fn validate_name(name: &str) -> Result<(), WorkspaceError> {
        if name.trim().is_empty() || name.chars().count() > 100 || name.chars().any(char::is_control) {
            return Err(WorkspaceError::InvalidName);
        }
        Ok(())
    }
    fn require_active(&self) -> Result<(), WorkspaceError> {
        if self.archived_at.is_some() {
            return Err(WorkspaceError::Archived);
        }
        Ok(())
    }
    fn require_owner(&self, actor: u64) -> Result<(), WorkspaceError> {
        self.require_active()?;
        if self.role(actor) != Some(Role::Owner) {
            return Err(WorkspaceError::NotOwner);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn does_not_remove_last_owner_while_members_remain() {
        let (mut w, _) = Workspace::create(7, "Team", 1).unwrap();
        let (mut i, _) = w.invite(1, 10, 5, 0).unwrap();
        w.accept_invitation(&mut i, 2, 4).unwrap();
        assert_eq!(w.leave(1, 5), Err(WorkspaceError::LastOwner));
        assert_eq!(w.role(1), Some(Role::Owner));
        w.transfer(1, 2).unwrap();
        w.leave(1, 5).unwrap();
        assert_eq!(w.role(2), Some(Role::Owner));
    }
    #[test]
    fn invitation_is_single_use_expires_and_is_workspace_scoped() {
        let (mut a, _) = Workspace::create(1, "A", 1).unwrap();
        let (mut b, _) = Workspace::create(2, "B", 1).unwrap();
        let (mut i, _) = a.invite(1, 100, 10, 0).unwrap();
        assert_eq!(
            b.accept_invitation(&mut i, 2, 2),
            Err(WorkspaceError::InvitationUnavailable)
        );
        assert_eq!(
            a.accept_invitation(&mut i, 2, 10),
            Err(WorkspaceError::InvitationUnavailable)
        );
        a.accept_invitation(&mut i, 2, 9).unwrap();
        assert_eq!(
            a.accept_invitation(&mut i, 3, 9),
            Err(WorkspaceError::InvitationUnavailable)
        );
    }
    #[test]
    fn invite_acceptance_rejects_malformed_or_existing_members_without_consuming_the_invite() {
        let (mut workspace, _) = Workspace::create(7, "Team", 1).unwrap();
        let (mut invitation, _) = workspace.invite(1, 10, 5, 0).unwrap();
        for (actor, now) in [(0, 1), (2, -1)] {
            assert_eq!(
                workspace.accept_invitation(&mut invitation, actor, now),
                Err(WorkspaceError::InvitationUnavailable)
            );
        }
        let mut malformed = invitation.clone();
        malformed.id = 0;
        assert_eq!(
            workspace.accept_invitation(&mut malformed, 2, 1),
            Err(WorkspaceError::InvitationUnavailable)
        );
        assert_eq!(
            workspace.accept_invitation(&mut invitation, 1, 1),
            Err(WorkspaceError::AlreadyMember)
        );
        assert_eq!(invitation.state, InvitationState::Pending);
        workspace.accept_invitation(&mut invitation, 2, 0).unwrap();
        assert_eq!(workspace.role(2), Some(Role::Member));
    }

    #[test]
    fn archived_workspaces_cannot_authorize_owner_only_operations() {
        let (mut workspace, _) = Workspace::create(7, "Team", 1).unwrap();
        workspace.leave(1, 100).unwrap();
        assert_eq!(workspace.authorize_deletion(1, true), Err(WorkspaceError::Archived));
    }

    #[test]
    fn last_departure_archives_until_deadline() {
        let (mut w, _) = Workspace::create(1, "Team", 1).unwrap();
        w.leave(1, 100).unwrap();
        assert_eq!(w.archived_at(), Some(100));
        assert_eq!(w.can_switch(1), Err(WorkspaceError::Archived));
        assert!(!w.can_purge(100 + ARCHIVE_RETENTION_SECONDS - 1));
        assert!(w.can_purge(100 + ARCHIVE_RETENTION_SECONDS));
    }

    #[test]
    fn only_a_reauthenticated_sole_owner_can_delete() {
        let (mut w, _) = Workspace::create(1, "Team", 1).unwrap();
        assert_eq!(w.authorize_deletion(2, true), Err(WorkspaceError::NotOwner));
        assert_eq!(
            w.authorize_deletion(1, false),
            Err(WorkspaceError::ReauthenticationRequired)
        );
        assert!(w.authorize_deletion(1, true).is_ok());
        let (mut invite, _) = w.invite(1, 1, 100, 0).unwrap();
        w.accept_invitation(&mut invite, 2, 1).unwrap();
        assert_eq!(w.authorize_deletion(1, true), Err(WorkspaceError::HasOtherMembers));
    }

    #[test]
    fn only_the_last_owner_can_recover_before_retention() {
        let (mut w, _) = Workspace::create(1, "Team", 1).unwrap();
        w.leave(1, 100).unwrap();
        assert_eq!(w.recover(2, 101), Err(WorkspaceError::RecoveryUnavailable));
        assert_eq!(
            w.recover(1, 100 + ARCHIVE_RETENTION_SECONDS),
            Err(WorkspaceError::RecoveryUnavailable)
        );
        w.recover(1, 101).unwrap();
        assert_eq!(w.role(1), Some(Role::Owner));
    }

    #[test]
    fn contradictory_persisted_state_fails_closed() {
        assert_eq!(
            Workspace::restore(1, "Team".into(), Some(100), Some(1), BTreeMap::from([(1, Role::Owner)])),
            Err(WorkspaceError::InvalidState)
        );
    }
}
