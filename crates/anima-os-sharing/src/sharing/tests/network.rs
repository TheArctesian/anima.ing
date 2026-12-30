//! Where the shares are open.
use serde_json::json;

use super::{ANNA, House, ROUTER, State};
use crate::{
    people::Right,
    sharing::world::{Caller, HOME},
};

const fn from(card: &'static str, address: &'static str) -> Caller {
    Caller { card, address }
}

#[test]
fn the_old_ports_of_windows_are_closed_for_everybody() {
    let (house, _) = House::with_anna();
    let rules = house.world.rules.borrow().clone().unwrap();
    for rule in ["tcp dport 139 drop", "udp dport { 137, 138 } drop"] {
        assert!(rules.lines().any(|line| line.trim() == rule), "{rules}");
    }
}

#[test]
fn only_a_computer_at_the_home_network_passes() {
    let (house, _) = House::with_anna();
    assert_eq!(house.right(ANNA, "Films"), Some(Right::Write));
    assert!(
        house
            .right_from(from("eth0", "fe80::20"), ANNA, "Films")
            .is_some()
    );
    for caller in [
        from("eth1", "192.168.1.20"),
        from("docker0", "172.17.0.2"),
        from("anaw1234", "192.168.1.20"),
        from("wg0", "10.8.0.2"),
        // The private link ends in a program of the server, so it arrives here.
        from("lo", "127.0.0.1"),
        from("lo", "192.168.1.10"),
        from("eth0", "203.0.113.9"),
        from("eth0", "100.64.0.9"),
        from("eth0", "10.0.0.9"),
        from("eth0", "192.168.2.20"),
        from("eth0", "2001:db8::9"),
    ] {
        let who = (caller.card, caller.address);
        assert_eq!(house.right_from(caller, ANNA, "Films"), None, "{who:?}");
    }
}

#[test]
fn nothing_is_shared_before_a_person_chose_the_network() {
    let mut house = House::new();
    house.add(ANNA, &[(house.films, "read")]);
    assert_eq!(house.sharing.state, State::NoNetwork);
    assert!(!house.world.has_samba());
    house.choose_network();
    assert_eq!(house.right(ANNA, "Films"), Some(Right::Read));
}

#[test]
fn a_network_is_chosen_only_while_the_server_is_on_it() {
    let mut house = House::new();
    for (card, router) in [("eth0", "aa:aa:aa:aa:aa:99"), ("eth9", ROUTER)] {
        let network = json!({"interface": card, "router": router});
        let request = json!({"action": "set-network", "network": network});
        assert_eq!(house.code(&request), "changed");
    }
    assert_eq!(house.sharing.record.home, None);
}

/// Another Wi-Fi with the same addresses is not home, and the way back needs no person.
#[test]
fn a_strange_network_gets_nothing() {
    let (mut house, _) = House::with_anna();
    let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
    house.world.cards.borrow_mut()[0].2 += 2;
    house
        .world
        .routers
        .borrow_mut()
        .insert("eth0", "bb:bb:bb:bb:bb:01");
    assert_eq!(house.sharing.follow().unwrap(), State::Away);
    assert!(!house.world.is_open(&connection) && !house.world.has_samba());
    assert_eq!(house.right(ANNA, "Films"), None);
    // Nobody asks the same strange router again and again.
    let asked = house.world.asked.get();
    house.sharing.follow().unwrap();
    assert_eq!(house.world.asked.get(), asked);

    house.world.cards.borrow_mut()[0].2 += 2;
    house.world.routers.borrow_mut().insert("eth0", ROUTER);
    assert_eq!(house.sharing.follow().unwrap(), State::On);
    assert_eq!(house.right(ANNA, "Films"), Some(Right::Write));
}

#[test]
fn a_link_that_blinks_at_home_ends_no_connection() {
    let (mut house, _) = House::with_anna();
    let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
    house.world.cards.borrow_mut()[0].2 += 2;
    house.sharing.follow().unwrap();
    assert!(house.world.is_open(&connection));
}

/// The gate is closed while the router is asked, so a strange network never passes, not even for
/// that second.
#[test]
fn the_gate_is_closed_until_the_router_answered() {
    let (mut house, _) = House::with_anna();
    house.world.cards.borrow_mut()[0].2 += 2;
    // The cards, the closed gate, and then the question to the router ends the program.
    house.world.steps.set(Some(2));
    let follow = std::panic::AssertUnwindSafe(|| drop(house.sharing.follow()));
    assert!(std::panic::catch_unwind(follow).is_err());
    assert!(house.world.has_samba());
    assert_eq!(house.right(ANNA, "Films"), None);
}

#[test]
fn a_router_that_does_not_answer_and_a_card_that_is_gone_close_all() {
    let (mut house, _) = House::with_anna();
    let asked = house.world.asked.get();
    house.world.cards.borrow_mut()[0].2 += 2;
    house.world.routers.borrow_mut().clear();
    assert_eq!(house.sharing.follow().unwrap(), State::Away);
    assert!(!house.world.has_samba());
    assert_eq!(
        house.world.asked.get(),
        3 + asked,
        "one lost packet is no reason"
    );
    house.world.routers.borrow_mut().insert("eth0", ROUTER);
    assert_eq!(house.sharing.follow().unwrap(), State::On);
    house.world.cards.borrow_mut().clear();
    assert_eq!(house.sharing.follow().unwrap(), State::Away);
    assert!(!house.world.has_samba());
}

#[test]
fn a_new_address_of_the_server_starts_samba_again() {
    let (mut house, _) = House::with_anna();
    // Samba listens at the address that it saw at its start.
    let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
    house.world.cards.borrow_mut()[0].1 = "192.168.1.11";
    house.sharing.follow().unwrap();
    assert!(house.world.has_samba() && !house.world.is_open(&connection));
    house.world.cards.borrow_mut()[0].1 = "192.168.7.10";
    house.sharing.follow().unwrap();
    assert_eq!(house.right(ANNA, "Films"), None);
    let new = from("eth0", "192.168.7.20");
    assert_eq!(house.right_from(new, ANNA, "Films"), Some(Right::Write));
}

#[test]
fn a_missing_table_ends_samba_and_comes_back_first() {
    let (mut house, _) = House::with_anna();
    *house.world.rules.borrow_mut() = None;
    house.world.broken.borrow_mut().insert("nft");
    assert_eq!(house.sharing.follow().unwrap(), State::Failed);
    assert!(!house.world.has_samba());
    house.world.broken.borrow_mut().clear();
    assert_eq!(house.sharing.follow().unwrap(), State::On);
    assert_eq!(
        house.right_from(from("eth1", "192.168.1.20"), ANNA, "Films"),
        None
    );
}
