use serde_json::{Value, json};

use super::{Hardware, Link, Net, hardware_address, links};

fn card(name: &str, number: u32, addresses: &[(&str, u8)]) -> Value {
    let addresses = addresses.iter();
    let addresses: Vec<_> = addresses
        .map(|(local, prefix)| json!({"family": "inet", "local": local, "prefixlen": prefix}))
        .collect();
    json!({"ifindex": number, "ifname": name, "operstate": "UP", "addr_info": addresses})
}

fn route(name: &str, router: &str) -> Value {
    json!({"dst": "default", "gateway": router, "dev": name, "flags": [], "metric": 100})
}

fn seen(cards: &[Value], routes: &[Value]) -> Vec<Link> {
    let real = |name: &str| {
        let real = !name.starts_with("docker") && !name.starts_with("wg");
        real.then_some(Hardware {
            wifi: name.starts_with("wl"),
            changes: 2,
        })
    };
    links(
        &serde_json::to_vec(cards).unwrap(),
        &serde_json::to_vec(routes).unwrap(),
        real,
    )
    .unwrap()
}

fn net(text: &str) -> Net {
    let (base, prefix) = text.split_once('/').unwrap();
    Net::new(base.parse().unwrap(), prefix.parse().unwrap())
}

#[test]
fn a_card_with_a_private_address_and_a_router_is_a_network() {
    let home = card(
        "enp1s0",
        2,
        &[
            ("192.168.1.10", 24),
            ("fd12::5", 64),
            ("fd12::6", 64),
            ("2001:db8::5", 64),
            ("fe80::1", 64),
        ],
    );
    let found = seen(&[json!({}), home], &[route("enp1s0", "192.168.1.1")]);
    assert_eq!(found.len(), 1);
    let place = &found[0].place;
    assert_eq!(place.interface, "enp1s0");
    assert_eq!(place.address.to_string(), "192.168.1.10");
    assert_eq!(place.network, net("192.168.1.0/24"));
    assert_eq!(found[0].router.to_string(), "192.168.1.1");
}

#[test]
fn nothing_else_can_be_home() {
    for (name, address, prefix, router) in [
        ("docker0", "172.17.0.1", 16, "172.17.0.2"),
        ("wg0", "10.8.0.2", 24, "10.8.0.1"),
        ("eth0", "203.0.113.7", 24, "203.0.113.1"),
        // The shared addresses of a provider, which the private link also uses.
        ("eth0", "100.64.0.7", 10, "100.64.0.1"),
        // More than the private part.
        ("eth0", "192.168.1.10", 8, "192.1.1.1"),
        ("eth0", "0.0.0.1", 0, "10.0.0.1"),
        ("eth0", "10.0.0.10", 7, "11.0.0.1"),
        ("eth0", "192.168.1.10", 33, "192.168.1.10"),
        ("eth0", "fd12::5", 64, "192.168.1.1"),
        // The router is not at the card.
        ("eth0", "192.168.1.10", 24, "192.168.2.1"),
        ("eth0\" accept", "192.168.1.10", 24, "192.168.1.1"),
        ("-eth0", "192.168.1.10", 24, "192.168.1.1"),
    ] {
        let found = seen(
            &[card(name, 2, &[(address, prefix)])],
            &[route(name, router)],
        );
        assert_eq!(found, [], "{name} {address}");
    }
    let mut off = card("eth0", 2, &[("192.168.1.10", 24)]);
    let way = [route("eth0", "192.168.1.1")];
    assert_eq!(seen(std::slice::from_ref(&off), &[]), []);
    assert_eq!(seen(std::slice::from_ref(&off), &way).len(), 1);
    off["operstate"] = json!("DOWN");
    assert_eq!(seen(&[off], &way), []);
}

#[test]
fn another_card_with_the_same_name_is_a_change() {
    let way = [route("eth0", "192.168.1.1")];
    let addresses = [("192.168.1.10", 24)];
    let first = seen(&[card("eth0", 2, &addresses)], &way);
    assert_eq!(first, seen(&[card("eth0", 2, &addresses)], &way));
    assert_ne!(first, seen(&[card("eth0", 3, &addresses)], &way));
}

#[test]
fn a_network_holds_only_its_own_addresses() {
    let home = net("192.168.1.0/24");
    let holds = |text: &str| home.holds(text.parse().unwrap());
    assert!(holds("192.168.1.255") && !holds("192.168.2.1"));
}

#[test]
fn the_answer_of_the_router_has_its_hardware_address() {
    let answer = "ARPING 192.168.1.1 from 192.168.1.10 eth1\n\
        Unicast reply from 192.168.1.1 [52:54:00:12:01:AA]  0.71ms\nSent 1 probes\n";
    assert_eq!(hardware_address(answer).unwrap(), "52:54:00:12:01:aa");
    assert_eq!(
        hardware_address("ARPING 192.168.1.1\nReceived 0 response(s)"),
        None
    );
}
