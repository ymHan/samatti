use std::{num::NonZeroUsize, time::SystemTime};

use crate::{DomainError, MessageId, RoomId, RoomSequence, UserId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextPolicy {
    max_bytes: NonZeroUsize,
    allow_whitespace_only: bool,
}

impl TextPolicy {
    pub fn new(max_bytes: NonZeroUsize, allow_whitespace_only: bool) -> Self {
        Self {
            max_bytes,
            allow_whitespace_only,
        }
    }

    pub(crate) fn validate(self, body: &str) -> Result<(), DomainError> {
        if body.is_empty() {
            return Err(DomainError::EmptyMessage);
        }
        if body.len() > self.max_bytes.get() {
            return Err(DomainError::MessageTooLong {
                actual_bytes: body.len(),
                max_bytes: self.max_bytes.get(),
            });
        }
        if !self.allow_whitespace_only && body.trim().is_empty() {
            return Err(DomainError::WhitespaceOnlyMessage);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    id: MessageId,
    room_id: RoomId,
    sender: UserId,
    body: String,
    sent_at: SystemTime,
    sequence: RoomSequence,
}

impl Message {
    pub(crate) fn text(
        id: MessageId,
        room_id: RoomId,
        sender: UserId,
        body: String,
        sent_at: SystemTime,
        sequence: RoomSequence,
    ) -> Self {
        Self {
            id,
            room_id,
            sender,
            body,
            sent_at,
            sequence,
        }
    }

    pub fn id(&self) -> &MessageId {
        &self.id
    }

    pub fn room_id(&self) -> &RoomId {
        &self.room_id
    }

    pub fn sender(&self) -> &UserId {
        &self.sender
    }

    pub fn body(&self) -> &str {
        &self.body
    }

    pub fn sent_at(&self) -> SystemTime {
        self.sent_at
    }

    pub fn sequence(&self) -> RoomSequence {
        self.sequence
    }
}
