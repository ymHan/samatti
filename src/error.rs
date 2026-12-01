use std::{error::Error, fmt};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    EmptyIdentifier,
    RoomAlreadyExists,
    RoomNotFound,
    RoomSnapshotMismatch,
    DirectParticipantsMustDiffer,
    NotAMember,
    EmptyMessage,
    WhitespaceOnlyMessage,
    MessageTooLong {
        actual_bytes: usize,
        max_bytes: usize,
    },
    RoomCounterExhausted,
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let description = match self {
            Self::EmptyIdentifier => "identifier must contain a non-whitespace character",
            Self::RoomAlreadyExists => "room already exists",
            Self::RoomNotFound => "room does not exist",
            Self::RoomSnapshotMismatch => "snapshot belongs to a different room",
            Self::DirectParticipantsMustDiffer => "a direct room requires two distinct users",
            Self::NotAMember => "actor is not a member of the room",
            Self::EmptyMessage => "message body is empty",
            Self::WhitespaceOnlyMessage => "message body contains only whitespace",
            Self::MessageTooLong {
                actual_bytes,
                max_bytes,
            } => {
                return write!(
                    f,
                    "message is {actual_bytes} bytes, exceeding the {max_bytes}-byte limit"
                );
            }
            Self::RoomCounterExhausted => "room version or event sequence is exhausted",
        };
        f.write_str(description)
    }
}

impl Error for DomainError {}
