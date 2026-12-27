//! The keys and the buttons that the hub releases before it closes its connection to the gateway
//! (RA-061, K4 Sections 4 and 5).

use guac_protocol::{Instruction, encode};

use super::{decoded, relay, relay_for};
use crate::Desktop;
use crate::relay::{ClientStep, Relay};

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
    let mut relay = relay_for(Desktop::Rdp, |policy| policy.view_only = true);
    assert_eq!(
        relay.on_client(decoded("3.key,2.97,1.1;")),
        ClientStep::Drop
    );
    assert_eq!(releases(&mut relay), "");
}

#[test]
fn ra_061_input_whose_numbers_do_not_read_does_not_reach_the_gateway() {
    let mut relay = relay();
    for wire in [
        "3.key,3.abc,1.1;",
        "3.key,3.+65,1.1;",
        "3.key,3. 65,1.1;",
        "3.key,10.9999999999,1.1;",
        "3.key,2.65,1.2;",
        "3.key,2.65,2.+1;",
        "5.mouse,1.x,1.0,1.1;",
        "5.mouse,2.+1,1.0,1.1;",
        "5.mouse,1.1,1.-,1.1;",
        "5.mouse,1.1,1.0,2.-1;",
        "5.mouse,3.NaN,1.0,1.1;",
    ] {
        assert_eq!(relay.on_client(decoded(wire)), ClientStep::Drop, "{wire}");
    }
    assert_eq!(releases(&mut relay), "");
}

#[test]
fn ra_061_a_key_past_the_bound_does_not_reach_the_gateway() {
    let mut relay = relay();
    let key = |keysym: u32, pressed: &str| {
        Instruction::new("key", [keysym.to_string(), pressed.to_owned()])
    };
    let passes = |relay: &mut Relay, i| matches!(relay.on_client(i), ClientStep::Forward(_));
    let went = (0..100)
        .filter(|keysym| passes(&mut relay, key(*keysym, "1")))
        .count();
    assert_eq!(went, 64);
    assert!(passes(&mut relay, key(5, "1")), "the repeat of a held key");
    assert!(passes(&mut relay, key(5, "0")));
    assert!(passes(&mut relay, key(99, "1")), "there is a place again");
    assert_eq!(relay.releases().len(), 64);
}

#[test]
fn ra_061_a_drag_that_ends_outside_the_screen_releases_its_button_at_the_edge() {
    let mut relay = relay_for(Desktop::Vnc, |_| {});
    assert_eq!(
        relay.on_client(decoded("5.mouse,2.-3,2.40,1.1;")),
        ClientStep::Forward(decoded("5.mouse,1.0,2.40,1.1;"))
    );
    assert_eq!(
        relay.on_client(decoded("5.mouse,2.30,4.-120,1.0;")),
        ClientStep::Forward(decoded("5.mouse,2.30,1.0,1.0;"))
    );
    assert_eq!(releases(&mut relay), "");
}
