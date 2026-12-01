use std::time::SystemTime;

use crate::{
    DomainError, Message, MessageId, OperationId, Room, RoomId, RoomKind, RoomSequence,
    RoomVersion, TextPolicy, UserId,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandContext {
    pub room_id: RoomId,
    pub actor: UserId,
    pub operation_id: OperationId,
    pub now: SystemTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    CreateDirect {
        peer: UserId,
    },
    CreateGroup,
    /// The caller assigns `message_id` after checking for a previous receipt.
    SendText {
        message_id: MessageId,
        body: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomPrecondition {
    Absent,
    Version(RoomVersion),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoomEventKind {
    RoomCreated { kind: RoomKind },
    MessageSent { message_id: MessageId },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomEvent {
    room_id: RoomId,
    sequence: RoomSequence,
    occurred_at: SystemTime,
    kind: RoomEventKind,
}

impl RoomEvent {
    pub fn room_id(&self) -> &RoomId {
        &self.room_id
    }

    pub fn sequence(&self) -> RoomSequence {
        self.sequence
    }

    pub fn occurred_at(&self) -> SystemTime {
        self.occurred_at
    }

    pub fn kind(&self) -> &RoomEventKind {
        &self.kind
    }
}

/// Result metadata to store under the room, actor, and operation ID.
/// The caller also retains the logical request for retry comparisons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationReceipt {
    room_id: RoomId,
    actor: UserId,
    operation_id: OperationId,
    sequence: RoomSequence,
    message_id: Option<MessageId>,
}

impl OperationReceipt {
    pub fn room_id(&self) -> &RoomId {
        &self.room_id
    }

    pub fn actor(&self) -> &UserId {
        &self.actor
    }

    pub fn operation_id(&self) -> &OperationId {
        &self.operation_id
    }

    pub fn sequence(&self) -> RoomSequence {
        self.sequence
    }

    pub fn message_id(&self) -> Option<&MessageId> {
        self.message_id.as_ref()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use = "a proposed change takes effect only after the caller commits it"]
pub struct ChangeSet {
    precondition: RoomPrecondition,
    room: Room,
    message: Option<Message>,
    event: RoomEvent,
    receipt: OperationReceipt,
}

impl ChangeSet {
    pub fn precondition(&self) -> RoomPrecondition {
        self.precondition
    }

    pub fn room(&self) -> &Room {
        &self.room
    }

    pub fn message(&self) -> Option<&Message> {
        self.message.as_ref()
    }

    pub fn event(&self) -> &RoomEvent {
        &self.event
    }

    pub fn receipt(&self) -> &OperationReceipt {
        &self.receipt
    }
}

/// Proposes a change for a new operation using the supplied room snapshot.
///
/// The caller resolves retries using stored receipts before calling `decide`.
/// For a send, compare the target room and exact body using the authenticated
/// actor's operation key. Caller-generated message IDs and times may differ
/// between retries.
pub fn decide(
    snapshot: Option<&Room>,
    command: Command,
    context: &CommandContext,
    policy: TextPolicy,
) -> Result<ChangeSet, DomainError> {
    if snapshot.is_some_and(|room| room.id() != &context.room_id) {
        return Err(DomainError::RoomSnapshotMismatch);
    }

    let (precondition, room, message) = match (snapshot, command) {
        (None, Command::CreateDirect { peer }) => {
            let room = Room::direct(context.room_id.clone(), context.actor.clone(), peer)?;
            (RoomPrecondition::Absent, room, None)
        }
        (None, Command::CreateGroup) => {
            let room = Room::group(context.room_id.clone(), context.actor.clone());
            (RoomPrecondition::Absent, room, None)
        }
        (None, Command::SendText { .. }) => return Err(DomainError::RoomNotFound),
        (Some(_), Command::CreateDirect { .. } | Command::CreateGroup) => {
            return Err(DomainError::RoomAlreadyExists);
        }
        (Some(snapshot), Command::SendText { message_id, body }) => {
            if snapshot.membership(&context.actor).is_none() {
                return Err(DomainError::NotAMember);
            }
            policy.validate(&body)?;
            let room = snapshot.with_next_event()?;
            let message = Message::text(
                message_id,
                context.room_id.clone(),
                context.actor.clone(),
                body,
                context.now,
                room.last_sequence(),
            );
            (
                RoomPrecondition::Version(snapshot.version()),
                room,
                Some(message),
            )
        }
    };

    let kind = match &message {
        Some(message) => RoomEventKind::MessageSent {
            message_id: message.id().clone(),
        },
        None => RoomEventKind::RoomCreated { kind: room.kind() },
    };
    let event = RoomEvent {
        room_id: context.room_id.clone(),
        sequence: room.last_sequence(),
        occurred_at: context.now,
        kind,
    };
    let receipt = OperationReceipt {
        room_id: context.room_id.clone(),
        actor: context.actor.clone(),
        operation_id: context.operation_id.clone(),
        sequence: room.last_sequence(),
        message_id: message.as_ref().map(|message| message.id().clone()),
    };
    Ok(ChangeSet {
        precondition,
        room,
        message,
        event,
        receipt,
    })
}
