//! The daemon that each channel shares goes with the nightly while its link serves it (R-764).

use std::path::{Path, PathBuf};

use super::super::{Precedence, enrolled_hub, precedence};
use crate::user_folders::Channel;

const STABLE_SOCKET: &str = "/Users/ada/Library/Application Support/anima-daemon/link.sock";
const NIGHTLY_SOCKET: &str =
    "/Users/ada/Library/Application Support/anima-daemon/link-nightly.sock";

#[expect(
    clippy::unnecessary_wraps,
    reason = "it stands in for the lookup of the shell, which has no socket without a home folder"
)]
fn socket_of(channel: Channel) -> Option<PathBuf> {
    Some(PathBuf::from(match channel {
        Channel::Stable => STABLE_SOCKET,
        Channel::Nightly => NIGHTLY_SOCKET,
    }))
}

fn served_by(sockets: &[&str]) -> impl Fn(&Path) -> bool {
    let served: Vec<PathBuf> = sockets.iter().map(PathBuf::from).collect();
    move |socket| served.iter().any(|one| one == socket)
}

/// The daemon writes its configuration in this form (MET-002); the token is not in it (MET-013).
fn daemon_folder_naming(hub: &str) -> tempfile::TempDir {
    let folder = tempfile::tempdir().expect("a folder");
    let config = format!(
        r#"{{"hub":"{hub}","device":"00000000-0000-0000-0000-000000000007","deviceName":"pop-os"}}"#
    );
    std::fs::write(folder.path().join("daemon.json"), config).expect("the configuration");
    folder
}

#[test]
fn r_new_nightlyapart_the_nightly_takes_the_daemon_from_the_link_of_the_stable_app() {
    let folder = daemon_folder_naming(&format!("unix:{STABLE_SOCKET}"));
    let enrolled = enrolled_hub(folder.path());
    let both = served_by(&[STABLE_SOCKET, NIGHTLY_SOCKET]);

    assert_eq!(
        precedence(Channel::Nightly, enrolled.as_deref(), socket_of, &both),
        Precedence::Take
    );
    assert_eq!(
        precedence(Channel::Stable, enrolled.as_deref(), socket_of, &both),
        Precedence::Leave,
        "the stable app leaves the daemon while the link of the nightly serves it"
    );
}

#[test]
fn r_new_nightlyapart_the_stable_app_takes_the_daemon_back_only_when_no_nightly_link_serves_it() {
    let enrolled = format!("unix:{NIGHTLY_SOCKET}");

    assert_eq!(
        precedence(
            Channel::Stable,
            Some(&enrolled),
            socket_of,
            served_by(&[STABLE_SOCKET])
        ),
        Precedence::Take
    );
    assert_eq!(
        precedence(
            Channel::Nightly,
            Some(&enrolled),
            socket_of,
            served_by(&[STABLE_SOCKET, NIGHTLY_SOCKET])
        ),
        Precedence::AsBefore,
        "the nightly does not enrol again a daemon that goes through its own link"
    );
}

#[test]
fn r_new_nightlyapart_a_daemon_of_no_link_is_left_to_the_device_of_the_hub() {
    let none_served = served_by(&[]);
    for enrolled in [None, Some("https://hub.example.org")] {
        for channel in Channel::BY_PRECEDENCE {
            assert_eq!(
                precedence(channel, enrolled, socket_of, &none_served),
                Precedence::AsBefore,
                "{channel:?} with {enrolled:?}"
            );
        }
    }
    let empty = tempfile::tempdir().expect("a folder");
    assert_eq!(enrolled_hub(empty.path()), None, "no daemon was enrolled");
}

#[test]
fn ch22_chat_only_uses_this_users_enrolment_for_the_selected_hub() {
    use super::super::location::enrolled_device;
    use std::os::unix::fs::PermissionsExt as _;
    let origin = "https://hub.example.test";
    let home = daemon_folder_naming(origin);
    let mode = |bits| {
        std::fs::set_permissions(home.path(), std::fs::Permissions::from_mode(bits)).unwrap();
    };
    mode(0o700);
    assert_eq!(
        enrolled_device(home.path(), origin).unwrap(),
        uuid::Uuid::from_u128(7)
    );
    assert!(enrolled_device(home.path(), "https://other.example.test").is_err());
    mode(0o755);
    assert!(enrolled_device(home.path(), origin).is_err());
    mode(0o700);
    let file = home.path().join("daemon.json");
    let other = home.path().join("other.json");
    std::fs::rename(&file, &other).unwrap();
    std::os::unix::fs::symlink(other, file).unwrap();
    assert!(enrolled_device(home.path(), origin).is_err());
}
