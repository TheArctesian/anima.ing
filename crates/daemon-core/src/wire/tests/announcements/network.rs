//! K8 Section 4: `networkInterfaces` (RA-075, TRL-004).

use super::*;
use crate::{
    readings::{InterfaceKind, NetworkInterface},
    wire::{BatchInterface, BatchInterfaceKind},
};

const WIRED: &str =
    r#"{"kind":"wired","mac":"3c:22:fb:aa:bb:cc","ipv4":["192.168.1.20/24"],"defaultRoute":true}"#;

fn wired() -> BatchInterface {
    serde_json::from_str(WIRED).unwrap()
}

type Change = fn(&mut BatchInterface);

fn with_interfaces(interfaces: Vec<BatchInterface>) -> impl FnOnce(&mut Batch) {
    move |batch: &mut Batch| batch.network_interfaces = Some(interfaces)
}

#[test]
fn ra_075_a_batch_without_interfaces_is_taken_and_leaves_them_unchanged() {
    assert!(!BATCH.contains("networkInterfaces"));
    assert_eq!(checked(|_| {}).unwrap().network_interfaces, None);
}

#[test]
fn ra_075_the_interfaces_reach_the_hub_as_sent_and_an_empty_list_too() {
    let accepted = checked(with_interfaces(vec![wired()])).unwrap();
    let expected = NetworkInterface {
        kind: InterfaceKind::Wired,
        mac: Some([0x3c, 0x22, 0xfb, 0xaa, 0xbb, 0xcc]),
        ipv4: vec!["192.168.1.20/24".parse().unwrap()],
        default_route: true,
    };
    assert_eq!(accepted.network_interfaces, Some(vec![expected.clone()]));
    assert_eq!(
        serde_json::to_string(&BatchInterface::from(&expected)).unwrap(),
        WIRED
    );
    let empty = checked(with_interfaces(Vec::new())).unwrap();
    assert_eq!(empty.network_interfaces, Some(Vec::new()));
}

#[test]
fn ra_075_an_interface_with_no_mac_and_no_route_is_written_short_and_an_unknown_kind_is_virtual() {
    let bare = BatchInterface {
        kind: BatchInterfaceKind::Wireless,
        mac: None,
        ipv4: Vec::new(),
        default_route: false,
    };
    assert_eq!(
        serde_json::to_string(&bare).unwrap(),
        r#"{"kind":"wireless"}"#
    );
    let newer: BatchInterface = serde_json::from_str(r#"{"kind":"cellular"}"#).unwrap();
    assert_eq!(newer.kind, BatchInterfaceKind::Virtual);
}

#[test]
fn ra_075_an_interface_that_breaks_k8_makes_the_batch_malformed() {
    let cases: [(&str, Change); 6] = [
        ("upper case", |one| {
            one.mac = Some("3C:22:FB:AA:BB:CC".to_owned());
        }),
        ("randomized", |one| {
            one.mac = Some("3e:22:fb:aa:bb:cc".to_owned());
        }),
        ("group", |one| {
            one.mac = Some("01:00:5e:00:00:01".to_owned());
        }),
        ("no prefix", |one| {
            one.ipv4 = vec!["192.168.1.20".to_owned()];
        }),
        ("leading zero", |one| {
            one.ipv4 = vec!["192.168.1.20/024".to_owned()];
        }),
        ("nine addresses", |one| {
            one.ipv4 = vec!["10.0.0.1/8".to_owned(); 9];
        }),
    ];
    for (case, change) in cases {
        let mut one = wired();
        change(&mut one);
        assert_malformed(case, with_interfaces(vec![one]));
    }
    assert_malformed("33 interfaces", with_interfaces(vec![wired(); 33]));
    assert_accepted("32 interfaces", with_interfaces(vec![wired(); 32]));
}

#[test]
fn log_007_the_debug_form_of_a_batch_interface_holds_no_mac_address() {
    let text = format!("{:?}", wired());
    assert!(!text.contains("3c:22"), "{text}");
}
