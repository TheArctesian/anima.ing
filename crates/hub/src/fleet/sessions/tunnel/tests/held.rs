//! The keys and the buttons that the hub releases before it closes its connection to the gateway
//! (RA-061, K4 Sections 4 and 5).

use guac_protocol::{Instruction, encode};

use super::super::{
    policy::Policy,
    relay::{ClientStep, Relay},
};
use super::{decoded, device, relay, relay_for};
use crate::fleet::sessions::Desktop;

fn send(relay: &mut Relay, wires: &[&str]) {
    for wire in wires {
        relay.on_client(decoded(wire));
    }
}

fn releases(relay: &mut Relay) -> String {
    relay.releases().iter().map(encode).collect()
}

#[test]
fn ra_061_each_key_that_is_down_is_released_once() {
    let mut relay = relay();
    send(
        &mut relay,
        &["3.key,5.65507,1.1;", "3.key,2.97,1.1;", "3.key,2.97,1.0;"],
    );
    assert_eq!(releases(&mut relay), "3.key,5.65507,1.0;");
    assert_eq!(releases(&mut relay), "", "the second close sends nothing");
}

#[test]
fn ra_061_the_buttons_that_are_down_are_released_where_the_pointer_was_then_the_keys() {
    let mut relay = relay_for(Desktop::Vnc, |_| {});
    send(
        &mut relay,
        &[
            "3.key,5.65505,1.1;",
            "5.mouse,2.10,2.20,1.1;",
            "5.mouse,2.30,2.40,1.1;",
        ],
    );
    assert_eq!(
        releases(&mut relay),
        "5.mouse,2.30,2.40,1.0;3.key,5.65505,1.0;"
    );
}

#[test]
fn ra_061_a_pointer_with_no_button_down_and_released_keys_need_nothing() {
    let mut relay = relay();
    send(
        &mut relay,
        &[
            "5.mouse,2.10,2.20,1.1;",
            "5.mouse,2.10,2.20,1.0;",
            "3.key,2.97,1.1;",
            "3.key,2.97,1.0;",
        ],
    );
    assert_eq!(releases(&mut relay), "");
}

#[test]
fn ra_061_a_view_only_session_forwards_no_input_so_it_holds_nothing() {
    let mut relay = Relay::new(Policy::of(Desktop::Rdp, &device("desk.lab"), true));
    assert_eq!(
        relay.on_client(decoded("3.key,2.97,1.1;")),
        ClientStep::Drop
    );
    assert_eq!(releases(&mut relay), "");
}

#[test]
fn ra_061_input_whose_numbers_do_not_read_and_keys_past_the_bound_are_not_held() {
    let mut relay = relay();
    send(&mut relay, &["3.key,3.abc,1.1;", "5.mouse,1.x,1.0,1.1;"]);
    assert_eq!(releases(&mut relay), "");
    for keysym in 0..100 {
        let key = Instruction::new("key", [keysym.to_string(), "1".to_owned()]);
        relay.on_client(key);
    }
    assert_eq!(relay.releases().len(), 64, "the record is bounded");
}
