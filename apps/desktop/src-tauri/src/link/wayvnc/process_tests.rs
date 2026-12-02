use super::*;
use std::os::unix::fs::PermissionsExt as _;

#[test]
fn supervisor_exit_closes_its_tunnel_but_a_stale_watcher_cannot_close_a_replacement() {
    let folder = tempfile::tempdir().unwrap();
    let program = folder.path().join("link");
    std::fs::write(
        &program,
        "#!/bin/sh\nprintf closed > \"$3/closed\"\nprintf '{\"open\":[]}'\n",
    )
    .unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
    let (old, old_reply) = fixture(700, (&program, folder.path()));
    old_reply
        .recv_timeout(Duration::from_secs(2))
        .unwrap()
        .unwrap();
    let (new, new_reply) = fixture(701, (&program, folder.path()));
    new_reply
        .recv_timeout(Duration::from_secs(2))
        .unwrap()
        .unwrap();
    *HOST.lock().unwrap() = Some(new);
    drop(old);
    thread::sleep(Duration::from_millis(100));
    assert!(!folder.path().join("closed").exists());
    assert!(super::super::running());
    HOST.lock()
        .unwrap()
        .as_mut()
        .unwrap()
        .input
        .as_mut()
        .unwrap()
        .write_all(b"exit\n")
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    while !folder.path().join("closed").exists() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(20));
    }
    assert!(
        folder.path().join("closed").exists(),
        "owned exit must close its tunnel"
    );
    assert!(!super::super::running());
    assert!(
        super::super::admit(&program, folder.path()).is_err(),
        "a dead host cannot reopen the port"
    );
}

fn fixture(
    sequence: u64,
    tunnel: (&Path, &Path),
) -> (Host, mpsc::Receiver<Result<(), &'static str>>) {
    let mut child = Command::new("/bin/sh")
        .args(["-c", "printf 'ready\\n'; read -r line"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let input = child.stdin.take();
    let reply = watch(child.stdout.take().unwrap(), sequence, tunnel);
    (
        Host {
            sequence,
            child,
            input,
        },
        reply,
    )
}
