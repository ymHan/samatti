use crate::{DomainError, RoomId, UserId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomKind {
    Direct,
    Group,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Owner,
    Member,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RoomVersion(u64);

impl RoomVersion {
    pub fn get(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RoomSequence(u64);

impl RoomSequence {
    pub fn get(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Membership {
    user_id: UserId,
    role: Role,
    joined_at: RoomSequence,
}

impl Membership {
    pub fn user_id(&self) -> &UserId {
        &self.user_id
    }

    pub fn role(&self) -> Role {
        self.role
    }

    pub fn joined_at(&self) -> RoomSequence {
        self.joined_at
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Room {
    id: RoomId,
    kind: RoomKind,
    memberships: Vec<Membership>,
    version: RoomVersion,
    last_sequence: RoomSequence,
}

impl Room {
    pub(crate) fn direct(id: RoomId, actor: UserId, peer: UserId) -> Result<Self, DomainError> {
        if actor == peer {
            return Err(DomainError::DirectParticipantsMustDiffer);
        }
        Ok(Self::new(
            id,
            RoomKind::Direct,
            [(actor, Role::Member), (peer, Role::Member)],
        ))
    }

    pub(crate) fn group(id: RoomId, owner: UserId) -> Self {
        Self::new(id, RoomKind::Group, [(owner, Role::Owner)])
    }

    fn new(id: RoomId, kind: RoomKind, members: impl IntoIterator<Item = (UserId, Role)>) -> Self {
        let last_sequence = RoomSequence(1);
        Self {
            id,
            kind,
            memberships: members
                .into_iter()
                .map(|(user_id, role)| Membership {
                    user_id,
                    role,
                    joined_at: last_sequence,
                })
                .collect(),
            version: RoomVersion(1),
            last_sequence,
        }
    }

    pub fn id(&self) -> &RoomId {
        &self.id
    }

    pub fn kind(&self) -> RoomKind {
        self.kind
    }

    pub fn memberships(&self) -> &[Membership] {
        &self.memberships
    }

    pub fn membership(&self, user_id: &UserId) -> Option<&Membership> {
        self.memberships
            .iter()
            .find(|member| member.user_id() == user_id)
    }

    pub fn version(&self) -> RoomVersion {
        self.version
    }

    pub fn last_sequence(&self) -> RoomSequence {
        self.last_sequence
    }

    pub(crate) fn with_next_event(&self) -> Result<Self, DomainError> {
        let version = self
            .version
            .0
            .checked_add(1)
            .ok_or(DomainError::RoomCounterExhausted)?;
        let sequence = self
            .last_sequence
            .0
            .checked_add(1)
            .ok_or(DomainError::RoomCounterExhausted)?;
        Ok(Self {
            version: RoomVersion(version),
            last_sequence: RoomSequence(sequence),
            ..self.clone()
        })
    }
}
