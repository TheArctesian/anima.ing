//! The hub's side of its runner (THR-264, THR-290, SEC-003, LOG-007): the sealed form of a copied
//! sign-in opens only with the key, the account, the program and the kind that sealed it; the plain type prints
//! nothing; the warning of a small hub follows K12 Section 9; and the hub holds no code of the
//! install or of the home of a run (TH217).

use std::{
    fmt,
    io::Write as _,
    marker::PhantomData,
    path::{Path, PathBuf},
};

use anima_runner_channel::{admission::Need, message::Limits};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use uuid::Uuid;

use super::{
    SignIn,
    load::{Reported, warns},
    sign_in::{self, Refused},
};
use crate::{
    fleet::{
        bots::{accounts::Kind, model::Program},
        credentials::{self, Vault, test_vault},
    },
    ids::AgentAccountId,
};

const MARKER: &[u8] = b"{\"refresh_token\":\"zq-sign-in-marker-5521\"}";

fn account() -> AgentAccountId {
    Uuid::now_v7().into()
}

fn other_vault() -> Vault {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    writeln!(file, "{}", STANDARD.encode([9_u8; 32])).unwrap();
    Vault::from_key_file(file.path()).unwrap()
}

#[test]
fn th204_a_sealed_sign_in_opens_with_the_same_key_account_program_and_kind() {
    let (vault, holder) = (
        test_vault(),
        (account(), Program::Codex, Kind::ComputerCopy),
    );
    let sealed = SignIn::new(MARKER.to_vec())
        .unwrap()
        .seal(&vault, holder)
        .unwrap();
    assert!(
        !sealed
            .ciphertext()
            .windows(MARKER.len())
            .any(|window| window == MARKER),
        "the sealed form holds the plain sign-in"
    );
    let opened = sign_in::open(&vault, &sealed, holder).unwrap();
    assert_eq!(opened.expose(), MARKER);
}

#[test]
fn thr_341_a_sealed_sign_in_moved_to_a_different_account_program_kind_or_key_does_not_open() {
    let (id, codex, copy) = (account(), Program::Codex, Kind::ComputerCopy);
    let sealed = SignIn::new(MARKER.to_vec())
        .unwrap()
        .seal(&test_vault(), (id, codex, copy))
        .unwrap();
    for (vault, holder) in [
        (test_vault(), (account(), codex, copy)),
        (test_vault(), (id, Program::ClaudeCode, copy)),
        (test_vault(), (id, codex, Kind::HubSignIn)),
        (test_vault(), (id, codex, Kind::ApiKey)),
        (other_vault(), (id, codex, copy)),
    ] {
        assert!(matches!(
            sign_in::open(&vault, &sealed, holder),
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

fn limits(memory_mib: u64, host_memory_mib: u64) -> Limits {
    Limits {
        memory_mib,
        processors: 1.0,
        host_memory_mib,
        host_processors: 4,
        free_disk_mib: 10_000,
    }
}

#[test]
fn k12_9_the_warning_shows_while_the_runner_is_not_up_or_sent_no_figures() {
    assert!(warns(None, Need::PLACEHOLDER));
    let silent = Reported {
        limits: None,
        slots: 2,
    };
    assert!(warns(Some(silent), Need::PLACEHOLDER));
}

#[test]
fn k12_9_the_warning_follows_the_memory_of_each_slot_and_what_is_left_for_the_hub() {
    let reported = |limits: &Limits, slots| {
        warns(
            Some(Reported {
                limits: Some(limits),
                slots,
            }),
            Need::PLACEHOLDER,
        )
    };
    let large = limits(2048, 7820);
    assert!(!reported(&large, 2), "1,024 MiB for each of two slots");
    assert!(reported(&large, 3), "below 1,024 MiB for each slot");
    assert!(reported(&large, 0), "no slot");
    assert!(
        reported(&limits(4096, 4096), 1),
        "nothing left for the hub and its database"
    );
    assert!(
        reported(&limits(512, 1536), 1),
        "HAG-002: a hosted hub of 1.5 GiB"
    );
    let measured = Need {
        run_mib: 256,
        hub_mib: 256,
    };
    let small = limits(512, 1536);
    let fits = Reported {
        limits: Some(&small),
        slots: 1,
    };
    assert!(!warns(Some(fits), measured), "the need is a parameter");
}

/// Each Rust file below `folder`.
fn sources(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(sources(&path));
        } else if path.extension().is_some_and(|kind| kind == "rs") {
            found.push(path);
        }
    }
    found
}

/// TH217 (K12 Sections 2.1 and 13; TH198 finding 1): the install of an agent program and the home
/// of a run are in the runner container. The crate `hub` names no login file, stages no install
/// script, starts no process group and starts no vendor program, so no script of a vendor and no
/// run can read a key of the hub.
#[test]
fn th217_the_hub_holds_no_code_that_installs_or_starts_a_vendor_program_or_writes_a_login_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let this = root.join("fleet/bots/runner/tests.rs");
    let banned = [
        ".credentials.json",
        "auth.json",
        ".install.sh",
        "\"/bin/sh\"",
        "process_group(",
        "Command::new(\"claude",
        "Command::new(\"codex",
        "runner::install",
        "runner::home",
        "write_sign_in(",
        "login_file(",
    ];
    for path in sources(&root).into_iter().filter(|path| *path != this) {
        let text = std::fs::read_to_string(&path).unwrap();
        for word in banned {
            assert!(
                !text.contains(word),
                "{} holds {word}: the install and the home of a run are the runner's (TH217)",
                path.display()
            );
        }
    }
}
