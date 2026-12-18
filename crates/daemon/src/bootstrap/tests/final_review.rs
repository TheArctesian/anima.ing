//! The bootstrap findings of the final U11 pass on the self-update (2026-12-18), kept as regression
//! tests: the units of the update before the check (B1), the run after a cut run (B2), the version
//! of the legacy daemon (B3), the lines and the loaded state of systemd (B4), the owner and the
//! mode of the unit files (B6) and the names of the dropped lines (B10).

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use proptest::prelude::*;

use super::machine::NewDaemon;
use super::run::{Bench, bench};
use super::{NEW_PROGRAM, key, legacy_unit, release_of, version};
use crate::bootstrap::command::replaced_program;
use crate::bootstrap::files;
use crate::bootstrap::journal::{self, Action, Phase};
use crate::bootstrap::layout::{DAEMON_UNIT, Paths};
use crate::bootstrap::legacy::{Found, Refusal, classify, dropped, read_unit};
use crate::bootstrap::machine::parse_show;
use crate::bootstrap::release::account::holds_no_capability;
use crate::bootstrap::release::fetched::note_legacy_version;
use crate::bootstrap::release::{
    LEGACY_VERSION_FILE, ReleaseError, ReleaseFolder, admits, legacy_version_of,
};
use crate::bootstrap::run::{BootstrapError, Outcome};
use crate::update::ReleaseKeys;

const LEGACY: &str = "/usr/local/bin/anima-daemon";

/// The journal of the run before says `phase`, as if that run had stopped there.
fn cut(bench: &Bench, phase: Phase) {
    let mut cut = journal::parse(&std::fs::read(bench.paths.journal()).unwrap()).unwrap();
    cut.phase = phase;
    std::fs::write(bench.paths.journal(), journal::render(&cut)).unwrap();
}

fn mode(path: &Path, mode: u32) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

/// B1: until the check passes, no unit of the update is enabled, so after a loss of power the
/// second unit does not act on a version with no check. Then both are enabled, the path unit now.
#[test]
fn rol_015_b1_the_units_of_the_update_are_enabled_only_after_the_check() {
    let mut bench = bench(NewDaemon::Good);
    bench.run.run(&mut bench.fake, false).unwrap();
    let calls = &bench.fake.calls;
    let start = calls
        .iter()
        .position(|call| call == "start anima-daemon.service")
        .unwrap();
    assert!(
        calls[..=start]
            .iter()
            .all(|call| !call.contains("anima-daemon-update")),
        "{calls:?}"
    );
    assert!(calls[..start].contains(&"enable anima-daemon.service".to_owned()));
    for call in [
        "enable --now anima-daemon-update.path",
        "enable anima-daemon-update.service",
    ] {
        assert!(
            calls[start..].contains(&call.to_owned()),
            "{call}: {calls:?}"
        );
    }
}

/// B1: a second unit that acted before the check leaves the previous and the older program in the
/// folder that the bootstrap made. The rollback removes them, so the folder goes and the legacy
/// daemon starts.
#[test]
fn rol_030_b1_a_rollback_after_a_second_unit_acted_starts_the_legacy_daemon() {
    let mut bench = bench(NewDaemon::Good);
    bench.run.run(&mut bench.fake, false).unwrap();
    cut(&bench, Phase::Checking);
    let update = &bench.paths.update;
    for program in [update.previous(), update.older()] {
        std::fs::write(&program, b"a program that the second unit kept").unwrap();
        std::fs::write(files::next_to(&program, ".link"), b"").unwrap();
    }
    let outcome = bench.run.run(&mut bench.fake, false).unwrap();
    assert_eq!(outcome, Outcome::CutRunRolledBack);
    assert!(!bench.paths.update.programs.exists());
    assert_eq!(bench.fake.running.as_deref(), Some(LEGACY));
}

/// B2: a run after a cut run only rolls back, with no release (the hub may be down, or the release
/// refused), and says so; the next run starts the bootstrap.
#[test]
fn b2_a_run_after_a_cut_run_only_rolls_back_with_no_release() {
    let mut bench = bench(NewDaemon::Good);
    bench.run.run(&mut bench.fake, false).unwrap();
    cut(&bench, Phase::Installing);
    let folder = bench.run.release.folder.clone();
    let away = folder.with_extension("away");
    std::fs::rename(&folder, &away).unwrap();
    let starts = bench.fake.starts;
    let outcome = bench.run.run(&mut bench.fake, false).unwrap();
    assert_eq!(outcome, Outcome::CutRunRolledBack);
    assert_eq!(bench.fake.running.as_deref(), Some(LEGACY));
    assert_eq!(
        bench.fake.starts,
        starts + 1,
        "only the legacy daemon starts"
    );
    assert!(!bench.paths.current().exists());
    let journal = journal::parse(&std::fs::read(bench.paths.journal()).unwrap()).unwrap();
    assert_eq!(journal.phase, Phase::RolledBack);
    std::fs::rename(&away, &folder).unwrap();
    assert!(matches!(
        bench.run.run(&mut bench.fake, false).unwrap(),
        Outcome::Kept { .. }
    ));
}

/// B2: only a run that begins fetches a release; the rollback of a cut run fetches nothing.
#[test]
fn b2_only_a_run_that_begins_fetches_a_release() {
    for planned in [Action::RollBackFirst, Action::AlreadyDone] {
        assert_eq!(replaced_program(&Outcome::Planned(planned)), None);
    }
    let begin = Outcome::Planned(Action::Begin {
        legacy_program: PathBuf::from(LEGACY),
    });
    assert_eq!(replaced_program(&begin), Some(Path::new(LEGACY)));
}

/// B3 (ROL-012): a release lower than the legacy daemon is refused; with an unknown legacy version
/// the rule of the version of this program stays.
#[test]
fn rol_012_b3_a_release_lower_than_the_legacy_daemon_is_refused() {
    let own = version("0.1.0");
    assert!(matches!(
        admits(version("0.12.3"), false, own, Some(version("0.12.5"))),
        Err(ReleaseError::LowerThanLegacy(legacy)) if legacy == version("0.12.5")
    ));
    assert!(admits(version("0.12.5"), false, own, Some(version("0.12.5"))).is_ok());
    assert!(admits(version("0.12.3"), false, own, None).is_ok());
    assert!(matches!(
        admits(version("0.0.9"), false, own, None),
        Err(ReleaseError::Lower)
    ));
    let root = tempfile::tempdir().unwrap();
    let secret = key();
    let public = release_of(root.path(), &secret, NEW_PROGRAM, version("0.12.3"));
    let folder = ReleaseFolder {
        folder: root.path().to_owned(),
        version: version("0.12.3"),
    };
    std::fs::write(
        root.path().join(LEGACY_VERSION_FILE),
        b"anima-daemon 0.12.5\n",
    )
    .unwrap();
    let legacy = folder.legacy_version();
    assert_eq!(legacy, Some(version("0.12.5")));
    let keys = ReleaseKeys::new(vec![public]);
    let target = release_record::Target::LinuxX8664;
    assert!(matches!(
        folder.verify(&keys, target, legacy),
        Err(ReleaseError::LowerThanLegacy(_))
    ));
    assert!(folder.verify(&keys, target, None).is_ok());
}

/// B3: the version is read only in the form that `anima-daemon --version` prints; each other text
/// is an unknown version.
#[test]
fn b3_the_legacy_version_is_read_strictly() {
    assert_eq!(
        legacy_version_of(b"anima-daemon 0.12.5\n"),
        Some(version("0.12.5"))
    );
    assert_eq!(
        legacy_version_of(b"anima-daemon 0.12.5"),
        Some(version("0.12.5"))
    );
    for printed in [
        &b"anima-daemon 0.12.05\n"[..],
        b"anima-daemon 0.12.5\n\n",
        b"anima-daemon 0.12.5 beta\n",
        b"anima-daemon v0.12.5\n",
        b"anima-agent 0.12.5\n",
        b" anima-daemon 0.12.5\n",
        b"anima-daemon 0.12\n",
        b"\xff\xfe",
        b"",
    ] {
        assert_eq!(legacy_version_of(printed), None, "{printed:?}");
    }
}

proptest! {
    /// B3: no output of the legacy program panics the parse, and a version comes only from the one
    /// form.
    #[test]
    fn b3_any_output_of_the_legacy_program_reads_without_a_panic(
        printed in proptest::collection::vec(any::<u8>(), 0..80)
    ) {
        if let Some(found) = legacy_version_of(&printed) {
            let line = format!("anima-daemon {found}");
            let with_end = format!("{line}\n");
            prop_assert!(printed == line.as_bytes() || printed == with_end.as_bytes());
        }
    }
}

/// B3: the fetch process notes what the legacy program printed for `--version`, with no
/// environment but `PATH`; a program that fails, does not end in time or prints too much gives an
/// unknown version.
#[test]
fn rol_012_b3_the_fetch_process_notes_only_a_version_printed_in_time() {
    let root = tempfile::tempdir().unwrap();
    let noted = |name: &str, body: &str| {
        let folder = root.path().join(name);
        std::fs::create_dir(&folder).unwrap();
        let program = root.path().join(format!("{name}.sh"));
        std::fs::write(&program, format!("#!/bin/sh\n{body}\n")).unwrap();
        mode(&program, 0o755);
        let started = std::time::Instant::now();
        note_legacy_version(&program, &folder, Duration::from_millis(500));
        assert!(started.elapsed() < Duration::from_secs(5), "{name}");
        let release = ReleaseFolder {
            folder: folder.clone(),
            version: version("0.12.5"),
        };
        (
            release.legacy_version(),
            std::fs::read(folder.join(LEGACY_VERSION_FILE)).ok(),
        )
    };
    let plain = r#"[ "$1" = --version ] && [ -z "$HOME" ] && [ "$PATH" = /usr/sbin:/usr/bin ] && echo "anima-daemon 0.12.5""#;
    assert_eq!(noted("plain", plain).0, Some(version("0.12.5")));
    assert_eq!(
        noted("fails", "echo 'anima-daemon 0.12.5'; exit 1"),
        (None, None)
    );
    assert_eq!(
        noted("slow", "sleep 3; echo 'anima-daemon 0.12.5'"),
        (None, None)
    );
    let (long, kept) = noted("long", "echo 'anima-daemon 0.12.5'; head -c 1000 /dev/zero");
    assert_eq!(long, None);
    assert_eq!(
        kept.map(|bytes| bytes.len()),
        Some(64),
        "at most 64 bytes are kept"
    );
}

/// B9: the fetch process goes on only with no capability in its effective and permitted sets.
#[test]
fn b9_a_process_that_holds_a_capability_is_refused() {
    let empty = "Name:\tanima-daemon\nCapInh:\t0000000000000000\nCapPrm:\t0000000000000000\nCapEff:\t0000000000000000\n";
    assert!(holds_no_capability(empty));
    assert!(!holds_no_capability(&empty.replace(
        "CapEff:\t0000000000000000",
        "CapEff:\t0000000000000400"
    )));
    assert!(!holds_no_capability(&empty.replace(
        "CapPrm:\t0000000000000000",
        "CapPrm:\t000001ffffffffff"
    )));
    assert!(!holds_no_capability(
        "Name:\tanima-daemon\nCapEff:\t0000000000000000\n"
    ));
    assert!(!holds_no_capability(
        &empty.replace("CapEff:\t0000000000000000", "CapEff:\t0 0")
    ));
}

/// B4: systemd continues a line only after an odd number of backslashes, drops a comment line also
/// inside a continued line, and ends a line at `\r` and `\0`; a line that it reads must not hide.
#[test]
fn b4_a_directive_after_an_even_backslash_a_comment_or_a_carriage_return_is_read() {
    let paths = Paths::system();
    let base = legacy_unit(&paths, LEGACY);
    let found = |extra: &str| {
        let text = base.replace("\n[Install]", &format!("\n{extra}[Install]"));
        classify(Some(&read_unit(&text)), &paths, false, &[])
    };
    for hidden in [
        "Description=x \\\\\nUser=root\n",
        "# a comment \\\nUser=root\n",
        "Description=x\rUser=root\n",
        "Description=x\0User=root\n",
    ] {
        assert_eq!(
            found(hidden),
            Found::Refused(Refusal::Account),
            "{hidden:?}"
        );
    }
    // A comment line inside a continued line is dropped, and the next line joins the first.
    assert!(matches!(
        found("Description=x \\\n# a comment\nUser=root\n"),
        Found::Legacy { .. }
    ));
    let marked = read_unit("\u{feff}[Service]\nUser=root\n");
    assert_eq!(
        marked.user.as_deref(),
        Some("root"),
        "a byte order mark is dropped"
    );
    let joined = read_unit("[Service]\nExecStart=/usr/bin/anima-daemon \\\r\n  run\r\n");
    assert_eq!(
        joined.exec.unwrap(),
        ["/usr/bin/anima-daemon    run"],
        "\\r\\n is one end of a line"
    );
}

/// B4: a unit or a drop-in file that changed on the disk since systemd loaded it is refused: the
/// list of drop-in files is that of the load, and the reload of the bootstrap would apply a file
/// that it did not read.
#[test]
fn b4_a_unit_that_changed_on_the_disk_since_its_load_is_refused() {
    assert!(parse_show("NeedDaemonReload=yes\n").needs_reload);
    assert!(!parse_show("NeedDaemonReload=no\n").needs_reload);
    let mut bench = bench(NewDaemon::Good);
    bench.fake.needs_reload = true;
    let refused = bench.run.run(&mut bench.fake, false);
    assert!(
        matches!(
            refused,
            Err(BootstrapError::Refused(Refusal::ChangedOnDisk))
        ),
        "{refused:?}"
    );
    assert_eq!(
        bench.fake.calls,
        Vec::<String>::new(),
        "no change before the refusal"
    );
    assert!(!bench.paths.update.programs.exists());
}

/// B6: a unit file or a drop-in file of the daemon, or its folder, that another account can write
/// is refused before any change.
#[test]
fn b6_a_unit_file_or_a_drop_in_that_another_account_can_write_is_refused() {
    let mut bench = bench(NewDaemon::Good);
    let folder = bench.paths.drop_ins();
    std::fs::create_dir_all(&folder).unwrap();
    let drop_in = folder.join("site.conf");
    std::fs::write(&drop_in, "[Service]\nMemoryMax=1G\n").unwrap();
    bench.fake.drop_ins = vec![drop_in.clone()];
    for (path, open) in [(&drop_in, 0o664), (&folder, 0o775)] {
        mode(path, open);
        let refused = bench.run.run(&mut bench.fake, false);
        assert!(
            matches!(&refused, Err(BootstrapError::Refused(Refusal::UnitFile(file))) if *file == drop_in),
            "{path:?} {open:o}: {refused:?}"
        );
        mode(path, if path == &folder { 0o755 } else { 0o644 });
    }
    assert_eq!(
        bench.fake.calls,
        Vec::<String>::new(),
        "no change before the refusals"
    );
    let unit = bench.paths.unit(DAEMON_UNIT);
    mode(&unit, 0o666);
    let refused = bench.run.run(&mut bench.fake, false);
    assert!(
        matches!(&refused, Err(BootstrapError::Refused(Refusal::UnitFile(file))) if *file == unit),
        "{refused:?}"
    );
    mode(&unit, 0o644);
    assert!(matches!(
        bench.run.run(&mut bench.fake, false).unwrap(),
        Outcome::Kept { .. }
    ));
}

/// B10 (LOG-007): only a name of the form of a directive is printed for a dropped line; the text
/// before `=` of any other line can be a value.
#[test]
fn log_007_b10_only_the_names_of_directives_are_printed() {
    let paths = Paths::system();
    let new = legacy_unit(&paths, "/usr/local/lib/anima-daemon/anima-daemon");
    let legacy = legacy_unit(&paths, LEGACY).replace(
        "[Service]\n",
        "[Service]\nIPAddressAllow=192.0.2.0/24\nhunter2 is the pass=1\ntoken-abc=1\nX=1\n",
    );
    assert_eq!(dropped(&legacy, &new), ["IPAddressAllow"]);
}
