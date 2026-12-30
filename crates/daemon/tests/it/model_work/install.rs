use anima_daemon::model::install::{installed, place_archive};
use daemon_core::model_work::cause::Cause;

use super::kit::{
    Entry, FAKE_RUNTIME, PROGRAM, archive, entry, folders, linked_archive, node, release, target,
};

type Links<'a> = &'a [(&'a str, &'a str)];

#[test]
fn a_whole_archive_is_installed_with_plain_modes() {
    let root = tempfile::tempdir().expect("a folder");
    let folders = folders(root.path());
    let file = archive(&[
        (PROGRAM, 0o4775, Some(FAKE_RUNTIME.as_bytes())),
        ("README", 0o666, Some(b"x")),
    ]);
    place_archive(file, &target(&folders, 0)).expect("installed");
    assert!(installed(&folders, &release(), &entry()));
    let meta = |name: &str| {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::metadata(folders.release(&release()).join(name))
            .expect("a file")
            .permissions()
            .mode()
            & 0o7777
    };
    assert_eq!(meta(PROGRAM), 0o755);
    assert_eq!(meta("README"), 0o644);
    assert_eq!(meta("bin"), 0o755);
}

#[test]
fn the_release_folder_is_0755_whatever_the_umask() {
    use std::os::unix::fs::PermissionsExt as _;
    let root = tempfile::tempdir().expect("a folder");
    let folders = folders(root.path());
    let file = archive(&[(PROGRAM, 0o755, Some(FAKE_RUNTIME.as_bytes()))]);
    // nextest runs each test in its own process, so the umask of this one touches no other test.
    let previous = rustix::process::umask(rustix::fs::Mode::from_raw_mode(0o077));
    let placed = place_archive(file, &target(&folders, 0));
    rustix::process::umask(previous);
    placed.expect("installed");
    let mode = std::fs::metadata(folders.release(&release()))
        .expect("the release folder")
        .permissions()
        .mode();
    assert_eq!(mode & 0o7777, 0o755);
}

#[test]
fn an_archive_that_breaks_a_rule_is_refused_and_leaves_nothing() {
    let cases: [&[Entry<'_>]; 5] = [
        &[(PROGRAM, 0o755, Some(b"x")), ("bin/link", 0o777, None)],
        &[
            (PROGRAM, 0o755, Some(b"x")),
            ("bin/Llama-Server", 0o755, Some(b"y")),
        ],
        &[
            (PROGRAM, 0o755, Some(b"x")),
            ("../escape", 0o644, Some(b"y")),
        ],
        &[("bin/other", 0o755, Some(b"x"))],
        &[
            (PROGRAM, 0o755, Some(b"x")),
            ("Bin/other", 0o755, Some(b"y")),
        ],
    ];
    for (index, entries) in cases.iter().enumerate() {
        let root = tempfile::tempdir().expect("a folder");
        let folders = folders(root.path());
        let refused = place_archive(archive(entries), &target(&folders, 0));
        assert_eq!(refused, Err(Cause::ArchiveRejected), "case {index}");
        assert!(!folders.release(&release()).exists(), "case {index}");
        assert!(!root.path().join("escape").exists());
    }
}

#[test]
fn a_link_to_a_file_of_the_archive_is_installed_as_a_copy_of_that_file() {
    use std::os::unix::fs::PermissionsExt as _;
    let root = tempfile::tempdir().expect("a folder");
    let folders = folders(root.path());
    // The links come first in the archive, before the files that they name.
    let links = [
        ("bin/libllama.so", "libllama.so.1"),
        ("lib/libggml.so", "../bin/libggml.so.0"),
        ("bin/libggml.so.0", "./libggml.so.0.9"),
        ("NOTICE", "README"),
    ];
    let file = linked_archive(
        &links,
        &[
            (PROGRAM, 0o755, Some(FAKE_RUNTIME.as_bytes())),
            ("bin/libllama.so.1", 0o775, Some(b"llama")),
            ("bin/libggml.so.0.9", 0o664, Some(b"ggml")),
            ("README", 0o644, Some(b"readme")),
        ],
    );
    place_archive(file, &target(&folders, 0)).expect("installed");
    let release = folders.release(&release());
    for (link, bytes, mode) in [
        ("bin/libllama.so", &b"llama"[..], 0o755),
        ("lib/libggml.so", b"ggml", 0o644),
        ("bin/libggml.so.0", b"ggml", 0o644),
        ("NOTICE", b"readme", 0o644),
    ] {
        let meta = std::fs::symlink_metadata(release.join(link)).expect("a file");
        assert!(meta.file_type().is_file(), "{link}");
        assert_eq!(meta.permissions().mode() & 0o7777, mode, "{link}");
        assert_eq!(std::fs::read(release.join(link)).expect("read"), bytes);
    }
}

#[test]
fn a_link_that_names_no_file_of_the_archive_is_refused_and_leaves_nothing() {
    let file: Entry<'_> = (PROGRAM, 0o755, Some(b"x"));
    let cases: [(Links<'_>, &[Entry<'_>]); 9] = [
        (&[("bin/link", "../../escape")], &[file]),
        (&[("bin/link", "../bin")], &[file]),
        (&[("bin/link", "missing")], &[file]),
        (&[("bin/a", "b"), ("bin/b", "a")], &[file]),
        (&[("bin/link", "")], &[file]),
        (&[("bin/link", "..")], &[file]),
        (&[("bin/link", "llama-server/")], &[file]),
        (&[("link", "/bin/llama-server")], &[file]),
        (
            &[("bin/link", "llama-server")],
            &[file, ("bin/link", 0o644, Some(b"y"))],
        ),
    ];
    for (index, (links, entries)) in cases.iter().enumerate() {
        let root = tempfile::tempdir().expect("a folder");
        let folders = folders(root.path());
        let refused = place_archive(linked_archive(links, entries), &target(&folders, 0));
        assert_eq!(refused, Err(Cause::ArchiveRejected), "case {index}");
        assert!(!folders.release(&release()).exists(), "case {index}");
    }
}

#[test]
fn the_files_at_the_machine_read_with_their_defaults() {
    use anima_daemon::model::machine_files::{MachineFileError, settings, sources};
    let home = tempfile::tempdir().expect("a folder");
    assert!(!settings(home.path()).expect("defaults").sandbox);
    let defaults = sources(home.path()).expect("none");
    assert_eq!(defaults.sources.len(), 4);
    let file = home.path().join("model-sources.json");
    std::fs::write(&file, r#"{"sources":[]}"#).unwrap();
    assert_eq!(sources(home.path()).unwrap().sources, []);
    std::fs::write(&file, "{").unwrap();
    assert!(matches!(
        sources(home.path()),
        Err(MachineFileError::Sources)
    ));
    std::fs::write(home.path().join("model-work.json"), r#"{"sandbox":true}"#).expect("written");
    assert!(settings(home.path()).expect("read").sandbox);
    std::fs::write(home.path().join("model-work.json"), r#"{"port":1}"#).expect("written");
    assert!(matches!(
        settings(home.path()),
        Err(MachineFileError::Settings(_))
    ));
}

#[test]
fn the_disk_reserve_stops_the_unpack() {
    let root = tempfile::tempdir().expect("a folder");
    let folders = folders(root.path());
    let file = archive(&[(PROGRAM, 0o755, Some(b"x"))]);
    assert_eq!(
        place_archive(file, &target(&folders, u64::MAX)),
        Err(Cause::LimitDisk)
    );
    assert!(!folders.release(&release()).exists());
}

#[tokio::test]
async fn an_install_with_no_room_for_the_archive_downloads_nothing() {
    use anima_daemon::model::install::{Place, install};
    let root = tempfile::tempdir().expect("a folder");
    let node = node(root.path());
    let place = Place {
        folders: &node.folders,
        sources: &node.sources,
        os: super::kit::OS.1,
        architecture: super::kit::ARCH.1,
        reserve: u64::MAX,
        program: std::path::Path::new(env!("CARGO_BIN_EXE_anima-daemon")),
    };
    // The address of the entry names no real file; the reserve refuses before a request.
    assert_eq!(install(&release(), &place).await, Err(Cause::LimitDisk));
}

#[test]
fn a_link_in_a_parent_folder_is_not_followed() {
    use anima_daemon::model::folders::private_below;
    let root = tempfile::tempdir().expect("a folder");
    let elsewhere = tempfile::tempdir().expect("a folder");
    let state = root.path().join("model-state");
    std::fs::create_dir(&state).expect("made");
    std::os::unix::fs::symlink(elsewhere.path(), state.join("servers")).expect("a link");
    assert!(private_below(&state, std::path::Path::new("servers/a/tmp")).is_err());
    assert!(!elsewhere.path().join("a").exists());
}

#[test]
fn the_missing_parents_of_a_folder_of_model_work_are_made_private() {
    use std::os::unix::fs::PermissionsExt as _;
    let root = tempfile::tempdir().expect("a folder");
    let deep = root.path().join("a/b/c");
    anima_daemon::model::folders::private_folder(&deep).expect("made");
    for part in ["a", "a/b", "a/b/c"] {
        let mode = std::fs::metadata(root.path().join(part))
            .expect("a folder")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o700, "{part}");
    }
    std::os::unix::fs::symlink(&deep, root.path().join("link")).expect("a link");
    assert_eq!(
        anima_daemon::model::folders::private_folder(&root.path().join("link"))
            .map_err(|error| error.kind()),
        Err(std::io::ErrorKind::PermissionDenied)
    );
}
