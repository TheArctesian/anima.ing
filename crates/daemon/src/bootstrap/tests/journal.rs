//! The decision of a run from its journal (a second run is safe).

use std::path::{Path, PathBuf};

use crate::bootstrap::journal::{Action, Journal, KeptUnit, Phase, decide, parse, render};
use crate::bootstrap::legacy::{Found, Refusal};

fn journal(phase: Phase) -> Journal {
    Journal {
        phase,
        version: "0.9.0".to_owned(),
        legacy_program: PathBuf::from("/usr/local/bin/anima-daemon"),
        made_programs: true,
        made_update_units: true,
        made_update_state: true,
        legacy_unit: KeptUnit {
            sha256: "0".repeat(64),
            mode: 0o644,
            uid: 0,
            gid: 0,
            enabled: true,
        },
    }
}

#[test]
fn u28_each_phase_and_installation_gives_one_action() {
    let current = Path::new("/usr/local/lib/anima-daemon/anima-daemon");
    let legacy = Found::Legacy {
        program: PathBuf::from("/usr/local/bin/anima-daemon"),
    };
    let begin = Action::Begin {
        legacy_program: PathBuf::from("/usr/local/bin/anima-daemon"),
    };
    for phase in [Phase::Installing, Phase::Checking] {
        for found in [&legacy, &Found::Bootstrapped, &Found::Partial] {
            assert_eq!(
                decide(Some(&journal(phase)), found, current),
                Action::RollBackFirst
            );
        }
    }
    for before in [
        None,
        Some(journal(Phase::Kept)),
        Some(journal(Phase::RolledBack)),
    ] {
        assert_eq!(decide(before.as_ref(), &legacy, current), begin);
        assert_eq!(
            decide(before.as_ref(), &Found::Bootstrapped, current),
            Action::AlreadyDone
        );
    }
    assert_eq!(
        decide(None, &Found::Partial, current),
        Action::Refuse(Refusal::Partial(current.to_owned()))
    );
}

#[test]
fn u28_a_journal_reads_back_and_one_with_an_unknown_field_does_not() {
    let kept = journal(Phase::Checking);
    assert_eq!(parse(&render(&kept)), Some(kept));
    let text = String::from_utf8(render(&journal(Phase::Kept))).unwrap();
    assert_eq!(
        parse(
            text.replace("\"phase\"", "\"other\": 1, \"phase\"")
                .as_bytes()
        ),
        None
    );
    assert_eq!(parse(b"\"kept\""), None);
}
