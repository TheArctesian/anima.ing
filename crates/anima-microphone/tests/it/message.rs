use anima_microphone::{
    caller::{Expected, requirement},
    message::{MessageError, Order, Permission, Reply},
};
use zeroize::Zeroizing;

#[test]
fn each_order_and_each_reply_reads_as_it_was_written() {
    let orders = [Order::Tell, Order::Ask, Order::Start, Order::Stop];
    let mut bytes = Vec::new();
    for order in orders {
        order.write(&mut bytes).unwrap();
    }
    let mut from = bytes.as_slice();
    for order in orders {
        assert_eq!(Order::read(&mut from).unwrap(), Some(order));
    }
    assert_eq!(Order::read(&mut from).unwrap(), None);

    let replies = [
        Reply::Permission(Permission::NotAsked),
        Reply::Permission(Permission::Restricted),
        Reply::Permission(Permission::Denied),
        Reply::Permission(Permission::Allowed),
        Reply::Samples(Zeroizing::new(vec![1, 0, 255, 127])),
        Reply::Stopped,
        Reply::NotOpened,
    ];
    let mut bytes = Vec::new();
    for reply in &replies {
        reply.write(&mut bytes).unwrap();
    }
    let mut from = bytes.as_slice();
    for reply in replies {
        assert_eq!(Reply::read(&mut from).unwrap(), Some(reply));
    }
}

#[test]
fn a_message_that_is_cut_unknown_or_too_long_is_refused() {
    assert!(matches!(
        Order::read(&mut [b'r', 0, 0].as_slice()),
        Err(MessageError::Io(_))
    ));
    assert!(matches!(
        Order::read(&mut [b'x', 0, 0, 0, 0].as_slice()),
        Err(MessageError::Unknown)
    ));
    assert!(matches!(
        Reply::read(&mut [b'd', 255, 255, 255, 255].as_slice()),
        Err(MessageError::Unknown)
    ));
}

#[test]
fn a_release_names_the_program_and_the_team_that_signed_both() {
    let application = requirement(Expected::Application, Some("ABCDE12345"));
    assert_eq!(
        application,
        "(identifier \"ing.anima.desktop\" or identifier \"ing.anima.desktop.nightly\") and anchor apple generic \
         and certificate leaf[subject.OU] = \"ABCDE12345\""
    );
    assert!(
        requirement(Expected::Microphone, Some("ABCDE12345"))
            .starts_with("identifier \"ing.anima.microphone\" and anchor apple generic")
    );
}
