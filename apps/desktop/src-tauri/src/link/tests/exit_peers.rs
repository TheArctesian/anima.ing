//! UPD-013, R-899: the devices that use this computer as a VPN exit, as its device link says.

use std::path::{Path, PathBuf};

use super::super::exit_peers::{ExitPeers, asked};
use super::runs::stand_in;
use crate::carried::run::ProgramError;

/// A link that answers `ctl -state <its folder> status` with `printed`, as `anima-link` does.
fn link_saying(folder: &Path, printed: &str) -> PathBuf {
    let asked = format!("ctl -state {} status", folder.display());
    stand_in(
        folder,
        &format!("[ \"$1 $2 $3 $4\" = \"{asked}\" ] || exit 9\necho '{printed}'"),
    )
}

/// A link program that fails with `said` as the first line of standard error.
fn link_failing(folder: &Path, said: &str) -> PathBuf {
    stand_in(folder, &format!("echo '{said}' >&2\nexit 1"))
}

const STATUS: &str =
    r#""role":"device","local":"127.0.0.1:41001","path":"direct","latencyMs":1,"openPorts":[]"#;

#[test]
fn upd_013_the_count_of_the_link_is_read_and_only_a_count_of_none_lets_the_restart_go() {
    for (count, used) in [(2, true), (1, true), (0, false)] {
        let folder = tempfile::tempdir().unwrap();
        let program = link_saying(
            folder.path(),
            &format!("{{{STATUS},\"exitPeers\":{count}}}"),
        );
        let peers = asked(Some(&program), folder.path(), &[]);
        assert_eq!(peers, ExitPeers::Counted(count), "{count}");
        assert_eq!(peers.may_be_used(), used, "{count}");
    }
}

#[test]
fn upd_013_a_computer_that_runs_no_link_shares_no_exit() {
    let folder = tempfile::tempdir().unwrap();
    let not_joined = folder.path().join("device");
    assert_eq!(asked(None, &not_joined, &[]), ExitPeers::NoLink);

    let program = link_failing(
        folder.path(),
        "anima-link: no anima-link runs on this state directory: dial unix /x/control.sock: connect: no such file or directory",
    );
    let peers = asked(Some(&program), folder.path(), &[]);
    assert_eq!(peers, ExitPeers::NoLink);
    assert!(!peers.may_be_used());
}

#[test]
fn upd_003_a_link_that_does_not_say_is_read_as_used_so_the_app_does_not_restart_by_itself() {
    let unread = [
        format!("{{{STATUS}}}"),
        format!("{{{STATUS},\"exitPeers\":-1}}"),
        format!("{{{STATUS},\"exitPeers\":1.5}}"),
        format!("{{{STATUS},\"exitPeers\":\"0\"}}"),
        format!("{{{STATUS},\"exitPeers\":4294967296}}"),
        r#"{"role":"hub","exitPeers":0}"#.to_owned(),
        "[0]".to_owned(),
        "the device link is ready".to_owned(),
    ];
    for printed in unread {
        let folder = tempfile::tempdir().unwrap();
        let program = link_saying(folder.path(), &printed);
        let peers = asked(Some(&program), folder.path(), &[]);
        assert_eq!(peers, ExitPeers::Unknown, "{printed}");
        assert!(peers.may_be_used(), "{printed}");
    }

    let folder = tempfile::tempdir().unwrap();
    for said in [
        "anima-link: unknown verb",
        "anima-link: the open ports could not be read: no anima-link runs on this state directory: ",
    ] {
        let program = link_failing(folder.path(), said);
        assert_eq!(
            asked(Some(&program), folder.path(), &[]),
            ExitPeers::Unknown,
            "{said}"
        );
    }
    assert_eq!(
        asked(None, folder.path(), &[]),
        ExitPeers::Unknown,
        "no link program"
    );
    let missing = folder.path().join("no-such-program");
    assert_eq!(
        asked(Some(&missing), folder.path(), &[]),
        ExitPeers::Unknown
    );
    for failed in [
        ProgramError::TimedOut,
        ProgramError::Unreadable,
        ProgramError::CouldNotStart,
    ] {
        let peers = ExitPeers::of(&Err(failed.clone()));
        assert_eq!(peers, ExitPeers::Unknown, "{failed:?}");
        assert!(peers.may_be_used(), "{failed:?}");
    }
}
