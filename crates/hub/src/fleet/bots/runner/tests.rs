//! The copied sign-in in the runner of the hub (THR-264, SEC-003, LOG-007): its sealed form opens
//! only with the key, the program and the node that sealed it; the plain type prints nothing; and
//! the size of a small hub (THR-290).

#[cfg(unix)]
mod isolation;

use std::{fmt, io::Write as _, marker::PhantomData};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use uuid::Uuid;

use super::{
    SignIn,
    load::{HubSize, SmallHub, cgroup_limit_mib, mem_total_mib},
    sign_in::{self, Refused},
};
use crate::{
    fleet::{
        bots::model::Program,
        credentials::{self, Vault, test_vault},
    },
    ids::DeviceId,
};

const MARKER: &[u8] = b"{\"refresh_token\":\"zq-sign-in-marker-5521\"}";

fn device() -> DeviceId {
    Uuid::now_v7().into()
}

fn other_vault() -> Vault {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "{}", STANDARD.encode([9_u8; 32])).unwrap();
    Vault::from_key_file(file.path()).unwrap()
}

#[test]
fn th204_a_sealed_sign_in_opens_with_the_same_key_program_and_node() {
    let (vault, node) = (test_vault(), device());
    let sealed = SignIn::new(MARKER.to_vec())
        .unwrap()
        .seal(&vault, (Program::Codex, node))
        .unwrap();
    assert!(
        !sealed
            .ciphertext()
            .windows(MARKER.len())
            .any(|window| window == MARKER),
        "the sealed form holds the plain sign-in"
    );
    let opened = sign_in::open(&vault, &sealed, (Program::Codex, node)).unwrap();
    assert_eq!(opened.expose(), MARKER);
}

#[test]
fn th204_a_sealed_sign_in_moved_to_a_different_program_or_node_or_key_does_not_open() {
    let (vault, node) = (test_vault(), device());
    let sealed = SignIn::new(MARKER.to_vec())
        .unwrap()
        .seal(&vault, (Program::Codex, node))
        .unwrap();
    for (vault, place) in [
        (test_vault(), (Program::ClaudeCode, node)),
        (test_vault(), (Program::Codex, device())),
        (other_vault(), (Program::Codex, node)),
    ] {
        assert!(matches!(
            sign_in::open(&vault, &sealed, place),
            Err(credentials::Error::Decrypt | credentials::Error::WrongKey)
        ));
    }
}

#[test]
fn th204_an_empty_or_oversized_sign_in_is_refused_with_no_byte_of_it() {
    assert!(matches!(SignIn::new(Vec::new()), Err(Refused::Empty)));
    let mut large = MARKER.to_vec();
    large.resize(super::LARGEST + 1, b'x');
    let Err(refused) = SignIn::new(large) else {
        panic!("a sign-in above the limit is kept");
    };
    assert!(!format!("{refused} {refused:?}").contains("zq-sign-in-marker"));
}

/// Autoref probes: the method of the trait with more references wins when its bound holds.
struct Probe<T>(PhantomData<T>);
trait Prints {
    fn prints(&self) -> bool {
        true
    }
}
impl<T: fmt::Debug> Prints for &Probe<T> {}
trait Silent {
    fn prints(&self) -> bool {
        false
    }
}
impl<T> Silent for Probe<T> {}
struct Shows<T>(PhantomData<T>);
trait Displays {
    fn displays(&self) -> bool {
        true
    }
}
impl<T: fmt::Display> Displays for &Shows<T> {}
trait Hidden {
    fn displays(&self) -> bool {
        false
    }
}
impl<T> Hidden for Shows<T> {}

#[test]
#[expect(
    clippy::needless_borrow,
    reason = "the two references choose the probe trait by autoref"
)]
fn th204_the_plain_sign_in_has_no_debug_and_no_display() {
    assert!(!(&&Probe::<SignIn>(PhantomData)).prints());
    assert!(!(&&Shows::<SignIn>(PhantomData)).displays());
    // The probes do see a type that prints.
    assert!((&&Probe::<String>(PhantomData)).prints());
    assert!((&&Shows::<String>(PhantomData)).displays());
}

#[test]
fn th204_the_login_file_of_each_program_stays_below_the_home_of_the_run() {
    for program in [Program::ClaudeCode, Program::Codex] {
        let file = std::path::Path::new(super::login_file(program));
        assert!(file.is_relative());
        assert!(
            file.components()
                .all(|part| matches!(part, std::path::Component::Normal(_)))
        );
    }
}

#[test]
fn th204_a_hub_below_either_value_or_of_unknown_size_is_small() {
    let limit = SmallHub {
        processors: 4,
        memory_mib: 8192,
    };
    let size = |processors, memory_mib| {
        Some(HubSize {
            processors,
            memory_mib,
        })
    };
    assert!(!limit.holds(size(4, 8192)));
    assert!(limit.holds(size(3, 64_000)));
    assert!(limit.holds(size(32, 8191)));
    assert!(limit.holds(None));
}

#[test]
fn th204_the_memory_of_the_hub_is_read_from_meminfo_and_the_cgroup_limit() {
    let meminfo = "MemFree:  100 kB\nMemTotal:       16303412 kB\nSwapTotal: 0 kB\n";
    assert_eq!(mem_total_mib(meminfo), Some(15921));
    for wrong in [
        "",
        "MemTotal: 12 MB\n",
        "MemTotal: x kB\n",
        "MemTotal: 1 kB extra\n",
    ] {
        assert_eq!(mem_total_mib(wrong), None, "{wrong:?}");
    }
    assert_eq!(cgroup_limit_mib("2147483648\n"), Some(2048));
    assert_eq!(cgroup_limit_mib("max\n"), None);
    assert_eq!(cgroup_limit_mib("-1"), None);
}
