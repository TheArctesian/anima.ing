//! The checks of the login file on real files: links, modes, owners and sizes (K8 Section 14.4).

use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::Path;

use daemon_core::wire::SignInCopyState;
use rustix::fs::FileType;

use crate::sign_ins::Program;
use crate::sign_ins::login_file::{Facts, judged_file, judged_folder, read};

const USER: u32 = 501;

fn file(mode: u32) -> Facts {
    Facts {
        file_type: FileType::RegularFile,
        owner: USER,
        mode,
        links: 1,
        size: 100,
    }
}

#[test]
#[expect(
    clippy::verbose_bit_mask,
    reason = "the mask names the group and other bits as `chmod` does"
)]
fn k8_14_4_each_mode_with_access_for_the_group_or_others_is_refused() {
    for mode in 0..=0o7777 {
        let judged = judged_file(&file(mode), USER);
        let private = mode & 0o077 == 0;
        assert_eq!(judged.is_ok(), private, "{mode:o}");
        let folder = Facts {
            file_type: FileType::Directory,
            ..file(mode)
        };
        assert_eq!(
            judged_folder(&folder, USER).is_ok(),
            mode & 0o022 == 0,
            "{mode:o}"
        );
    }
}

#[test]
fn k8_14_4_the_type_the_owner_the_links_and_the_size_are_checked() {
    let refused = Err(SignInCopyState::Refused);
    for file_type in [
        FileType::Directory,
        FileType::Symlink,
        FileType::Fifo,
        FileType::Socket,
    ] {
        assert_eq!(
            judged_file(
                &Facts {
                    file_type,
                    ..file(0o600)
                },
                USER
            ),
            refused
        );
    }
    assert_eq!(judged_file(&file(0o600), USER + 1), refused);
    assert_eq!(
        judged_file(
            &Facts {
                links: 2,
                ..file(0o600)
            },
            USER
        ),
        refused
    );
    let sized = |size| {
        judged_file(
            &Facts {
                size,
                ..file(0o600)
            },
            USER,
        )
    };
    assert_eq!(sized(0), Err(SignInCopyState::Unreadable));
    assert_eq!(sized(65_536), Ok(()));
    assert_eq!(sized(65_537), Err(SignInCopyState::TooLarge));
    let other = Facts {
        file_type: FileType::Directory,
        ..file(0o700)
    };
    assert_eq!(judged_folder(&other, USER + 1), refused);
    assert_eq!(
        judged_folder(&file(0o700), USER),
        refused,
        "a file is not a folder"
    );
}

fn user() -> u32 {
    rustix::process::getuid().as_raw()
}

/// A home folder with `.codex` (mode 0700) and its `auth.json` of `bytes` and `mode`.
fn home_with(bytes: &[u8], mode: u32) -> tempfile::TempDir {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join(".codex");
    std::fs::create_dir(&folder).unwrap();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).unwrap();
    write(&folder.join("auth.json"), bytes, mode);
    home
}

fn write(path: &Path, bytes: &[u8], mode: u32) {
    std::fs::write(path, bytes).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

fn state(home: &Path) -> Result<(), SignInCopyState> {
    read(home, Program::Codex, user()).map(|_| ())
}

#[test]
fn k8_14_4_a_private_file_of_one_object_is_read() {
    let home = home_with(br#"{"tokens":{"refresh_token":"x"}}"#, 0o600);
    let bytes = read(home.path(), Program::Codex, user()).unwrap();
    assert_eq!(bytes.expose(), br#"{"tokens":{"refresh_token":"x"}}"#);
    let no_folder = tempfile::tempdir().unwrap();
    assert_eq!(state(no_folder.path()), Err(SignInCopyState::Missing));
    std::fs::remove_file(home.path().join(".codex/auth.json")).unwrap();
    assert_eq!(state(home.path()), Err(SignInCopyState::Missing));
    assert_eq!(
        read(home.path(), Program::Codex, user() + 1).map(|_| ()),
        Err(SignInCopyState::Refused),
        "a folder of a different user"
    );
}

#[test]
fn k8_14_4_a_hostile_file_gives_a_state_and_no_bytes() {
    let exposed = home_with(b"{}", 0o644);
    assert_eq!(state(exposed.path()), Err(SignInCopyState::Refused));
    let large = home_with(&vec![b' '; 65_537], 0o600);
    assert_eq!(state(large.path()), Err(SignInCopyState::TooLarge));
    let array = home_with(b"[\"SECRET\"]", 0o600);
    assert_eq!(state(array.path()), Err(SignInCopyState::Unreadable));
    let two = home_with(b"{} {}", 0o600);
    assert_eq!(state(two.path()), Err(SignInCopyState::Unreadable));
    let empty = home_with(b"", 0o600);
    assert_eq!(state(empty.path()), Err(SignInCopyState::Unreadable));

    let elsewhere = tempfile::tempdir().unwrap();
    write(&elsewhere.path().join("real.json"), b"{}", 0o600);
    let linked = home_with(b"{}", 0o600);
    let file = linked.path().join(".codex/auth.json");
    std::fs::remove_file(&file).unwrap();
    symlink(elsewhere.path().join("real.json"), &file).unwrap();
    assert_eq!(
        state(linked.path()),
        Err(SignInCopyState::Refused),
        "a link"
    );

    let hard = home_with(b"{}", 0o600);
    std::fs::hard_link(
        hard.path().join(".codex/auth.json"),
        hard.path().join("copy"),
    )
    .unwrap();
    assert_eq!(
        state(hard.path()),
        Err(SignInCopyState::Refused),
        "two links"
    );

    let fifo = home_with(b"{}", 0o600);
    let named = fifo.path().join(".codex/auth.json");
    std::fs::remove_file(&named).unwrap();
    nix::unistd::mkfifo(&named, nix::sys::stat::Mode::from_bits_truncate(0o600)).unwrap();
    assert_eq!(
        state(fifo.path()),
        Err(SignInCopyState::Refused),
        "a FIFO, without a wait"
    );
}

#[test]
fn k8_14_4_a_folder_that_is_a_link_or_open_to_others_is_refused() {
    let open = home_with(b"{}", 0o600);
    let folder = open.path().join(".codex");
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o777)).unwrap();
    assert_eq!(state(open.path()), Err(SignInCopyState::Refused));

    let real = home_with(b"{}", 0o600);
    let home = tempfile::tempdir().unwrap();
    symlink(real.path().join(".codex"), home.path().join(".codex")).unwrap();
    assert_eq!(state(home.path()), Err(SignInCopyState::Refused));
}
