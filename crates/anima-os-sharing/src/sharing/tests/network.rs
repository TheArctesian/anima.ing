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
        // Each network has these addresses, also a strange one.
        from("eth0", "fe80::20"),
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
    // Whoever came while there was no table goes, so each connection ends.
    let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
    *house.world.rules.borrow_mut() = None;
    assert_eq!(house.sharing.follow().unwrap(), State::On);
    assert!(house.world.has_samba() && !house.world.is_open(&connection));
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

/// New rules also come when the router has to say again who it is. They must not hide that there
/// were none.
#[test]
fn a_missing_table_ends_samba_also_when_the_link_or_the_choice_is_new() {
    let (mut house, _) = House::with_anna();
    let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
    house.world.cards.borrow_mut()[0].2 += 1;
    *house.world.rules.borrow_mut() = None;
    assert_eq!(house.sharing.follow().unwrap(), State::On);
    assert!(house.world.has_samba() && !house.world.is_open(&connection));

    let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
    *house.world.rules.borrow_mut() = None;
    house.choose_network();
    assert!(house.world.has_samba() && !house.world.is_open(&connection));
    // With the table a new link ends nothing.
    let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
    house.world.cards.borrow_mut()[0].2 += 1;
    assert_eq!(house.sharing.follow().unwrap(), State::On);
    assert!(house.world.is_open(&connection));
}

/// Another network behind the same switch: the link does not change.
#[test]
fn a_strange_router_with_no_change_of_the_link_closes_all() {
    let (mut house, _) = House::with_anna();
    let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
    let mut routers = house.world.routers.borrow_mut();
    routers.insert("eth0", "bb:bb:bb:bb:bb:01");
    drop(routers);
    assert_eq!(house.sharing.follow().unwrap(), State::Away);
    assert!(!house.world.is_open(&connection) && !house.world.has_samba());
    let list = house.ask(&json!({"action": "list"})).unwrap();
    assert_eq!(list["networks"][0]["home"], false);
    // One wrong answer does not stay.
    house.world.routers.borrow_mut().insert("eth0", ROUTER);
    assert_eq!(house.sharing.follow().unwrap(), State::On);
    assert_eq!(house.right(ANNA, "Films"), Some(Right::Write));
}

#[test]
fn a_silent_router_is_borne_for_a_while_only() {
    let (mut house, _) = House::with_anna();
    let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
    for start in [0, 45] {
        house.world.routers.borrow_mut().clear();
        house.world.time.set(start + 44);
        // Each request is a look too. Their number does not count.
        for _ in 0..20 {
            house.ask(&json!({"action": "list"})).unwrap();
            assert_eq!(house.sharing.follow().unwrap(), State::On);
        }
        // One answer, and the time begins again.
        house.world.time.set(start + 45);
        house.world.routers.borrow_mut().insert("eth0", ROUTER);
        assert_eq!(house.sharing.follow().unwrap(), State::On);
    }
    assert!(house.world.is_open(&connection));
    house.world.routers.borrow_mut().clear();
    // A silent look is no answer, so it does not begin the time again.
    for passed in [15, 30] {
        house.world.time.set(90 + passed);
        assert_eq!(house.sharing.follow().unwrap(), State::On);
    }
    house.world.time.set(90 + 45);
    assert_eq!(house.sharing.follow().unwrap(), State::Away);
    assert!(!house.world.is_open(&connection) && !house.world.has_samba());
}

#[test]
fn one_wrong_answer_ends_nothing_and_two_do() {
    let (mut house, _) = House::with_anna();
    let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
    house.world.wrong.set(1);
    assert_eq!(house.sharing.follow().unwrap(), State::On);
    assert!(house.world.is_open(&connection));
    house.world.wrong.set(2);
    assert_eq!(house.sharing.follow().unwrap(), State::Away);
    assert!(!house.world.is_open(&connection));
    // Silence after a wrong answer is not the silence of the home router.
    assert_eq!(house.sharing.follow().unwrap(), State::On);
    house.world.wrong.set(1);
    house.world.routers.borrow_mut().clear();
    assert_eq!(house.sharing.follow().unwrap(), State::Away);
}

/// Nothing of an earlier answer counts, also when the person takes the same network again.
#[test]
fn a_chosen_network_is_asked_anew() {
    let (mut house, _) = House::with_anna();
    house.world.routers.borrow_mut().clear();
    house.sharing.follow().unwrap();
    house.world.routers.borrow_mut().insert("eth0", ROUTER);
    let network = json!({"interface": "eth0", "router": ROUTER});
    // The card twice, the question for the choice, and the closed gate before the next question.
    house.world.steps.set(Some(4));
    let choose = json!({"action": "set-network", "network": network});
    let choose = std::panic::AssertUnwindSafe(|| drop(house.ask(&choose)));
    assert!(std::panic::catch_unwind(choose).is_err());
    assert_eq!(house.right(ANNA, "Films"), None);
}

/// The time in which the server is on another network and the program did not look yet.
#[test]
fn the_kernel_closes_the_gate_without_the_program() {
    let (mut house, _) = House::with_anna();
    let (_, connection) = house.world.open(HOME, ANNA, "Films").unwrap();
    house.world.age.set(59);
    assert!(house.world.is_open(&connection));
    house.world.age.set(60);
    assert!(!house.world.is_open(&connection));
    // Each look opens it for the next while, with no new start of Samba.
    house.sharing.follow().unwrap();
    assert!(house.world.is_open(&connection));
    // Another address of the server is another network.
    house.world.cards.borrow_mut()[0].1 = "192.168.1.99";
    assert!(!house.world.is_open(&connection));
}
