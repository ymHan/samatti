//! Synchronous domain rules for direct and group chat.
//!
//! Callers supply the authenticated actor, identifiers, clock, and room snapshot.
//! A successful [`decide`] call proposes a change. Apply its [`RoomPrecondition`]
//! and persist the room, message, event, and receipt atomically before reporting
//! success to a client.

mod command;
mod error;
mod identity;
mod message;
mod room;

pub use command::{
    ChangeSet, Command, CommandContext, OperationReceipt, RoomEvent, RoomEventKind,
    RoomPrecondition, decide,
};
pub use error::DomainError;
pub use identity::{MessageId, OperationId, RoomId, UserId};
pub use message::{Message, TextPolicy};
pub use room::{Membership, Role, Room, RoomKind, RoomSequence, RoomVersion};
