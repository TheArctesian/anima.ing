use std::fs;

use super::super::kept;
use crate::user_folders::Channel;

/// Mode 0700 whatever the umask (0002 on Ubuntu): the socket is refused below a folder that the group can write to.
pub fn private_tempdir() -> tempfile::TempDir {
    use std::os::unix::fs::PermissionsExt;
    let folder = tempfile::tempdir().unwrap();
    fs::set_permissions(folder.path(), fs::Permissions::from_mode(0o700)).unwrap();
    folder
}

#[test]
fn hmd_054_a_folder_that_others_can_reach_or_a_link_gives_no_socket() {
    use std::os::unix::fs::PermissionsExt;
    let folder = private_tempdir();
    let open = folder.path().join("open");
    fs::create_dir(&open).unwrap();
    fs::set_permissions(&open, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(kept::private_socket(&open, Channel::Stable), None);

    let private = folder.path().join("private");
    kept::private_socket(&private, Channel::Stable).unwrap();
    let linked = folder.path().join("linked");
    std::os::unix::fs::symlink(&private, &linked).unwrap();
    assert_eq!(kept::private_socket(&linked, Channel::Stable), None);

    let long = folder.path().join("a".repeat(100));
    assert_eq!(
        kept::private_socket(&long, Channel::Stable),
        None,
        "too long for a socket"
    );
}

/// The link refuses to start with a socket that it cannot make, so the app gives it none (R-317).
#[test]
fn hmd_054_a_socket_that_the_link_would_refuse_is_not_given_to_it() {
    use std::os::unix::fs::PermissionsExt;
    let folder = private_tempdir();
    let shared = folder.path().join("shared");
    fs::create_dir(&shared).unwrap();
    fs::set_permissions(&shared, fs::Permissions::from_mode(0o777)).unwrap();
    assert_eq!(
        kept::private_socket(&shared.join("daemon"), Channel::Stable),
        None
    );
    fs::set_permissions(&shared, fs::Permissions::from_mode(0o1777)).unwrap();
    assert!(
        kept::private_socket(&shared.join("daemon"), Channel::Stable).is_some(),
        "the sticky bit"
    );

    let private = folder.path().join("private");
    let socket = kept::private_socket(&private, Channel::Stable).unwrap();
    fs::write(&socket, "not a socket").unwrap();
    assert_eq!(kept::private_socket(&private, Channel::Stable), None);
}

#[test]
fn the_folder_of_the_daemon_is_where_the_daemon_looks_for_it() {
    use std::path::Path;
    let home = Path::new("/home/me");
    assert_eq!(
        kept::daemon_folder(Path::new("/Users/me"), true, Some(Path::new("/x"))),
        Path::new("/Users/me/Library/Application Support/anima-daemon")
    );
    assert_eq!(
        kept::daemon_folder(home, false, None),
        Path::new("/home/me/.config/anima-daemon")
    );
    assert_eq!(
        kept::daemon_folder(home, false, Some(Path::new("/home/me/conf"))),
        Path::new("/home/me/conf/anima-daemon")
    );
    assert_eq!(
        kept::daemon_folder(home, false, Some(Path::new("relative"))),
        Path::new("/home/me/.config/anima-daemon")
    );
}
