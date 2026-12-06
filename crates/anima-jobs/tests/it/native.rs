//! The sandbox profile of a native job on a real Mac (task W4-mac; PRO-022, PRO-067, PRO-068,
//! PRO-006): under the profile that the jobs program makes, a process of the user that runs the
//! tests cannot read a stand-in of the token of the daemon or the home folder of the person, writes
//! only in its job folder, and connects to no hidden socket and no service on the loopback address.
//! The build user, the rule of the firewall and the launch daemon need root: they are a human check
//! (`HT-NEW-macjobs`).

use std::{
    net::TcpListener,
    os::unix::{fs::PermissionsExt as _, net::UnixListener},
    path::{Path, PathBuf},
    process::{Command, ExitCode, Stdio},
};

use anima_jobs::native::probe;
use daemon_core::work::native::{Walls, profile};

const SANDBOX_EXEC: &str = "/usr/bin/sandbox-exec";

struct Place {
    _root: tempfile::TempDir,
    root: PathBuf,
    job: PathBuf,
    hidden: PathBuf,
    socket: PathBuf,
}

fn place() -> Place {
    let dir = tempfile::tempdir().expect("a folder");
    let root = dir.path().canonicalize().expect("the real path");
    let job = root.join("job");
    let hidden = root.join("daemon");
    std::fs::create_dir(&job).expect("the job folder");
    std::fs::create_dir(&hidden).expect("the folder of the daemon");
    std::fs::write(hidden.join("token"), "anima_device_SECRETTOKENVALUE\n").expect("the token");
    Place {
        _root: dir,
        socket: root.join("hidden.sock"),
        root,
        job,
        hidden,
    }
}

fn walls(place: &Place) -> String {
    profile(&Walls {
        job: place.job.clone(),
        writable: Vec::new(),
        hidden: vec![place.hidden.clone()],
        sockets: vec![place.socket.clone()],
    })
    .expect("a profile")
}

/// Whether `script` succeeds in the job folder, under `profile` when one is given.
fn succeeds(place: &Place, profile: Option<&str>, script: &str) -> bool {
    let mut command = Command::new(profile.map_or("/bin/sh", |_| SANDBOX_EXEC));
    if let Some(profile) = profile {
        command.args(["-p", profile, "/bin/sh"]);
    }
    command.args(["-c", script]);
    command
        .current_dir(&place.job)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("the shell")
        .success()
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").expect("a home folder"))
}

#[test]
fn pro_022_a_native_job_cannot_read_the_token_of_the_daemon_or_the_home_folder() {
    let place = place();
    let profile = walls(&place);
    let token = place.hidden.join("token");
    let read_token = format!("cat '{}'", token.display());
    assert!(
        succeeds(&place, None, &read_token),
        "the test reads the token itself"
    );
    assert!(!succeeds(&place, Some(&profile), &read_token));
    let list_hidden = format!("ls '{}'", place.hidden.display());
    assert!(!succeeds(&place, Some(&profile), &list_hidden));
    if home().starts_with("/Users") {
        let list_home = format!("ls '{}'", home().display());
        assert!(succeeds(&place, None, &list_home));
        assert!(!succeeds(&place, Some(&profile), &list_home));
    } else {
        println!(
            "skipped the home folder: {} is not below /Users",
            home().display()
        );
    }
    assert!(succeeds(&place, Some(&profile), "ls /usr/bin >/dev/null"));
}

#[test]
fn pro_068_a_native_job_writes_in_its_job_folder_only() {
    let place = place();
    let profile = walls(&place);
    let inside = place.job.join("out");
    let outside = place.root.join("outside");
    assert!(succeeds(
        &place,
        Some(&profile),
        &format!(
            "echo x > '{}' && mkdir '{}/deep'",
            inside.display(),
            place.job.display()
        ),
    ));
    assert!(inside.exists());
    assert!(!succeeds(
        &place,
        Some(&profile),
        &format!("echo x > '{}'", outside.display()),
    ));
    assert!(!outside.exists());
}

#[test]
fn pro_067_a_native_job_connects_to_no_hidden_socket_and_no_loopback_service() {
    let place = place();
    let profile = walls(&place);
    let socket = UnixListener::bind(&place.socket).expect("the stand-in socket");
    socket.set_nonblocking(true).expect("nonblocking");
    std::fs::set_permissions(&place.socket, std::fs::Permissions::from_mode(0o666))
        .expect("the mode of the socket");
    let service = TcpListener::bind("127.0.0.1:0").expect("the stand-in service");
    service.set_nonblocking(true).expect("nonblocking");
    let port = service.local_addr().expect("the address").port();
    let to_socket = format!("/usr/bin/nc -U '{}' </dev/null", place.socket.display());
    let to_service = format!("/usr/bin/nc -z -G 2 127.0.0.1 {port}");
    assert!(
        succeeds(&place, None, &to_service),
        "the test reaches the service itself"
    );
    assert!(!succeeds(&place, Some(&profile), &to_socket));
    assert!(!succeeds(&place, Some(&profile), &to_service));
    assert!(socket.accept().is_err(), "the hidden socket was reached");
    let _ = service.accept();
    assert!(
        service.accept().is_err(),
        "the service was reached under the profile"
    );
}

/// PRO-064: with no rule of the firewall for this user, a datagram to the loopback address goes
/// out, so the probe refuses, and a folder that does not exist is no proof of a wall.
#[test]
fn pro_064_the_probe_refuses_a_machine_with_no_rule() {
    let place = place();
    let missing = place.root.join("missing");
    let arguments = |folder: &Path, address: &str| {
        vec![folder.as_os_str().to_owned(), "--".into(), address.into()]
    };
    let refused = format!("{:?}", ExitCode::FAILURE);
    let run = |arguments: &[std::ffi::OsString]| format!("{:?}", probe::run(arguments));
    assert_eq!(run(&arguments(&place.hidden, "127.0.0.1")), refused);
    assert_eq!(run(&arguments(&missing, "192.0.2.1")), refused);
}
