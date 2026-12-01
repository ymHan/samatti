use std::{num::NonZeroUsize, time::SystemTime};

use samatti::{
    Command, CommandContext, DomainError, MessageId, OperationId, Role, RoomEventKind, RoomId,
    RoomKind, RoomPrecondition, TextPolicy, UserId, decide,
};

fn context(actor: &str, operation: &str) -> CommandContext {
    CommandContext {
        room_id: RoomId::new("room-1").unwrap(),
        actor: UserId::new(actor).unwrap(),
        operation_id: OperationId::new(operation).unwrap(),
        now: SystemTime::UNIX_EPOCH,
    }
}

fn send(body: &str) -> Command {
    Command::SendText {
        message_id: MessageId::new("message-1").unwrap(),
        body: body.to_owned(),
    }
}

#[test]
fn direct_room_and_message_share_the_same_event_sequence() {
    let creator = context("alice", "create");
    let sender = context("bob", "send");
    let policy = TextPolicy::new(NonZeroUsize::new(8).unwrap(), false);
    let created = decide(
        None,
        Command::CreateDirect {
            peer: sender.actor.clone(),
        },
        &creator,
        policy,
    )
    .unwrap();
    let room = created.room();

    assert_eq!(created.precondition(), RoomPrecondition::Absent);
    assert_eq!(
        created.event().kind(),
        &RoomEventKind::RoomCreated {
            kind: RoomKind::Direct
        }
    );
    assert_eq!(room.memberships().len(), 2);
    assert_eq!(room.membership(&sender.actor).unwrap().joined_at().get(), 1);
    assert_eq!(room.last_sequence().get(), 1);

    let proposed = decide(Some(room), send(" hi "), &sender, policy).unwrap();
    let message = proposed.message().unwrap();

    assert_eq!(
        proposed,
        decide(Some(room), send(" hi "), &sender, policy).unwrap()
    );
    assert_eq!(room.version().get(), 1);
    assert_eq!(room.last_sequence().get(), 1);
    assert_eq!(
        proposed.precondition(),
        RoomPrecondition::Version(room.version())
    );
    assert_eq!(proposed.room().version().get(), 2);
    assert_eq!(proposed.event().sequence().get(), 2);
    assert_eq!(message.sequence(), proposed.event().sequence());
    assert_eq!(message.sequence(), proposed.room().last_sequence());
    assert_eq!(message.room_id(), room.id());
    assert_eq!(message.sender(), &sender.actor);
    assert_eq!(message.body(), " hi ");
    assert_eq!(message.sent_at(), sender.now);
    assert_eq!(
        proposed.event().kind(),
        &RoomEventKind::MessageSent {
            message_id: message.id().clone()
        }
    );
    assert_eq!(proposed.receipt().room_id(), room.id());
    assert_eq!(proposed.receipt().actor(), &sender.actor);
    assert_eq!(proposed.receipt().operation_id(), &sender.operation_id);
    assert_eq!(proposed.receipt().sequence(), message.sequence());
    assert_eq!(proposed.receipt().message_id(), Some(message.id()));
}

#[test]
fn group_send_checks_membership_and_text_policy() {
    let owner = context("alice", "create");
    let outsider = context("bob", "send");
    let limit = NonZeroUsize::new(4).unwrap();
    let policy = TextPolicy::new(limit, false);
    let group = decide(None, Command::CreateGroup, &owner, policy).unwrap();
    let room = group.room();
    let owner_send = context("alice", "send");

    assert_eq!(room.kind(), RoomKind::Group);
    assert_eq!(room.memberships().len(), 1);
    assert_eq!(room.membership(&owner.actor).unwrap().role(), Role::Owner);
    assert_eq!(
        decide(Some(room), send("hi"), &outsider, policy),
        Err(DomainError::NotAMember)
    );
    assert_eq!(
        decide(Some(room), send(""), &owner_send, policy),
        Err(DomainError::EmptyMessage)
    );
    assert_eq!(
        decide(Some(room), send(" \t"), &owner_send, policy),
        Err(DomainError::WhitespaceOnlyMessage)
    );
    assert_eq!(
        decide(Some(room), send("한글"), &owner_send, policy),
        Err(DomainError::MessageTooLong {
            actual_bytes: 6,
            max_bytes: 4
        })
    );
    assert!(decide(Some(room), send("한!"), &owner_send, policy).is_ok());
    assert!(
        decide(
            Some(room),
            send(" \t"),
            &owner_send,
            TextPolicy::new(limit, true)
        )
        .is_ok()
    );
}

#[test]
fn room_commands_require_the_correct_snapshot() {
    let actor = context("alice", "create");
    let policy = TextPolicy::new(NonZeroUsize::new(8).unwrap(), false);
    let group = decide(None, Command::CreateGroup, &actor, policy).unwrap();
    let mut wrong_room = context("alice", "send");
    wrong_room.room_id = RoomId::new("room-2").unwrap();

    assert_eq!(
        decide(
            None,
            Command::CreateDirect {
                peer: actor.actor.clone()
            },
            &actor,
            policy
        ),
        Err(DomainError::DirectParticipantsMustDiffer)
    );
    assert_eq!(
        decide(Some(group.room()), Command::CreateGroup, &actor, policy),
        Err(DomainError::RoomAlreadyExists)
    );
    assert_eq!(
        decide(None, send("hi"), &actor, policy),
        Err(DomainError::RoomNotFound)
    );
    assert_eq!(
        decide(Some(group.room()), send("hi"), &wrong_room, policy),
        Err(DomainError::RoomSnapshotMismatch)
    );
}
