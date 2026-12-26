//! The link member: what `anima-link hub` is told.

use std::num::NonZeroU16;
use std::path::PathBuf;

use super::tests::{carried, folders};
use super::{LinkPaths, RelayController, SOCKET_PATH_LIMIT, link};
use crate::Folders;

#[test]
fn f_6_the_link_keeps_its_state_below_the_hub_root_and_sends_to_the_hubs_socket() {
    let spec = link(&carried(), &folders(), &LinkPaths::default()).unwrap();

    assert_eq!(
        spec.program,
        PathBuf::from("/srv/hub root/programs/current/bin/anima-link")
    );
    assert_eq!(
        spec.args,
        [
            "hub",
            "-state",
            "/srv/hub root/link",
            "-target",
            "/srv/s/link.sock"
        ]
    );
    assert_eq!(spec.env, []);
}

#[test]
fn hmd_076_the_link_is_given_the_relay_list_of_the_run_as_it_is() {
    let paths = LinkPaths {
        relay: Some("a.example:443,b.example:443".to_owned()),
        ..LinkPaths::default()
    };

    let spec = link(&carried(), &folders(), &paths).unwrap();

    assert_eq!(
        spec.args,
        [
            "hub",
            "-state",
            "/srv/hub root/link",
            "-target",
            "/srv/s/link.sock",
            "-relay",
            "a.example:443,b.example:443"
        ]
    );
}

#[test]
fn hmd_094_the_link_is_given_the_relay_controller_and_its_token_file() {
    let paths = LinkPaths {
        controller: Some(RelayController {
            address: "https://relay.example.net".to_owned(),
            token_file: "/srv/hub root/relay-token".into(),
        }),
        ..LinkPaths::default()
    };

    let spec = link(&carried(), &folders(), &paths).unwrap();

    assert_eq!(
        spec.args[5..],
        [
            "-relay-keys",
            "https://relay.example.net",
            "-relay-keys-token-file",
            "/srv/hub root/relay-token"
        ]
    );
}

#[test]
fn drs_002_the_link_is_given_the_udp_port_of_the_run() {
    let paths = LinkPaths {
        udp_port: NonZeroU16::new(41641),
        ..LinkPaths::default()
    };

    let spec = link(&carried(), &folders(), &paths).unwrap();

    assert_eq!(spec.args[5..], ["-udp-port", "41641"]);
}

#[test]
fn f_6_a_socket_path_that_the_system_cannot_have_is_refused_before_the_link_starts() {
    let root = |length: usize| {
        let root = PathBuf::from(format!("/{}", "r".repeat(length - 1)));
        Folders::new(root, PathBuf::from("/srv/s")).unwrap()
    };
    let longest = SOCKET_PATH_LIMIT - "/link/control.sock".len();

    let refused = link(&carried(), &root(longest + 1), &LinkPaths::default()).unwrap_err();

    assert_eq!(refused.length, SOCKET_PATH_LIMIT + 1);
    assert!(refused.to_string().contains("control.sock"), "{refused}");
    assert!(link(&carried(), &root(longest), &LinkPaths::default()).is_ok());
}
