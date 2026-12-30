//! A holder of an enrolment before this one. A new enrolment has a new key, so the runner can
//! never reach that holder again, and it keeps the lock of the folder. It ends here, and its
//! agents end with it (THR-113): no daemon could show, answer or stop them any more.

use std::{io, path::Path, time::Duration};

use super::LinkError;

/// The holder gives each agent 3 s to end; the rest is for a busy computer.
const END_WAIT: Duration = Duration::from_secs(15);

/// Whether a holder answered with the certificate of a different enrolment. No other failure of
/// the connection says that the holder is out of reach for good.
pub(in crate::threads) fn of_other_enrolment(error: &LinkError) -> bool {
    let LinkError::Io(error) = error else {
        return false;
    };
    error
        .get_ref()
        .and_then(|reason| reason.downcast_ref::<rustls::Error>())
        .is_some_and(|reason| matches!(reason, rustls::Error::InvalidCertificate(_)))
}

/// Ends the process that listens at the holder's socket in `dir`, when it is a holder of `dir`.
/// Returns whether it is gone.
pub(super) async fn end(dir: &Path) -> bool {
    let Some(pid) = found(dir).await else {
        return false;
    };
    super::super::tree::signal(pid, rustix::process::Signal::TERM);
    let ended = tokio::time::timeout(END_WAIT, gone(pid)).await.is_ok();
    tracing::info!(
        ended,
        "the holder of an enrolment before this one was told to end"
    );
    ended
}

async fn found(dir: &Path) -> Option<u32> {
    let at = dir.to_owned();
    let holder = tokio::task::spawn_blocking(move || holder_of(&at)).await;
    let pid = holder.ok().and_then(Result::ok).flatten();
    if pid.is_none() {
        tracing::warn!("the holder of an enrolment before this one could not be identified");
    }
    pid
}

async fn gone(pid: u32) {
    while super::super::tree::alive(pid) {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// The folder is private to this user, so only a program of this user can listen in it, and the
/// arguments keep a signal away from any program but a holder of this folder.
#[cfg(target_os = "macos")]
fn holder_of(dir: &Path) -> io::Result<Option<u32>> {
    use nix_peer::sys::socket::{getsockopt, sockopt};
    use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

    if !crate::config::private_file::folder_private(dir)? {
        return Ok(None);
    }
    let socket = dir.join(crate::threads::holder_channel::SOCKET);
    let stream = std::os::unix::net::UnixStream::connect(socket)?;
    let peer = getsockopt(&stream, sockopt::LocalPeerPid)?;
    let Ok(peer) = u32::try_from(peer) else {
        return Ok(None);
    };
    let pid = Pid::from_u32(peer);
    let mut system = System::new().map_err(io::Error::other)?;
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always),
    );
    let holds = system.process(pid).is_some_and(|process| {
        let arguments = process.cmd();
        arguments.get(1).is_some_and(|verb| verb == "holder")
            && arguments
                .get(2)
                .is_some_and(|folder| folder == dir.as_os_str())
    });
    Ok(holds.then_some(peer))
}

/// Elsewhere the key of the channel does not change with an enrolment that the user makes.
#[cfg(not(target_os = "macos"))]
#[expect(clippy::unnecessary_wraps, reason = "the macOS lookup can fail")]
fn holder_of(_: &Path) -> io::Result<Option<u32>> {
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_certificate_of_a_different_enrolment_says_that_the_holder_is_out_of_reach() {
        let tls =
            |error: rustls::Error| LinkError::Io(io::Error::new(io::ErrorKind::InvalidData, error));
        assert!(of_other_enrolment(&tls(
            rustls::CertificateError::UnknownIssuer.into()
        )));
        assert!(!of_other_enrolment(&tls(
            rustls::Error::HandshakeNotComplete
        )));
        assert!(!of_other_enrolment(&LinkError::NoHolder));
        assert!(!of_other_enrolment(
            &io::Error::from(io::ErrorKind::ConnectionRefused).into()
        ));
    }

    /// A program with the arguments `<verb> <folder> --channel` that listens at the socket.
    #[cfg(target_os = "macos")]
    fn listener(dir: &Path, verb: &str) -> (std::process::Child, tempfile::TempDir) {
        const LISTEN: &str = "use IO::Socket::UNIX; my $s = IO::Socket::UNIX->new(\
             Local => \"$ARGV[0]/hold.tls\", Listen => 1) or die; sleep 60;";
        let script = tempfile::tempdir().unwrap();
        std::fs::write(script.path().join(verb), LISTEN).unwrap();
        let child = std::process::Command::new("/usr/bin/perl")
            .arg(verb)
            .arg(dir)
            .arg("--channel")
            .current_dir(script.path())
            .spawn()
            .unwrap();
        let end = std::time::Instant::now() + Duration::from_secs(10);
        while !dir.join("hold.tls").exists() {
            assert!(std::time::Instant::now() < end, "the stand-in listens");
            std::thread::sleep(Duration::from_millis(10));
        }
        (child, script)
    }

    #[cfg(target_os = "macos")]
    #[tokio::test]
    async fn thr_113_a_holder_of_an_enrolment_before_ends_and_no_other_program_does() {
        use std::os::unix::fs::PermissionsExt as _;
        for (verb, ends) in [("holder", true), ("other", false)] {
            let dir = tempfile::tempdir_in("/tmp").unwrap();
            let folder = dir.path().canonicalize().unwrap();
            std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).unwrap();
            let (mut child, _script) = listener(&folder, verb);
            // The daemon that started the holder may be gone; here a thread reaps it.
            let (say, said) = std::sync::mpsc::channel();
            let pid = child.id();
            std::thread::spawn(move || say.send(child.wait().is_ok()));

            assert_eq!(end(&folder).await, ends, "{verb}");

            if !ends {
                assert!(super::super::super::tree::alive(pid), "{verb} goes on");
                super::super::super::tree::signal(pid, rustix::process::Signal::KILL);
            }
            assert!(said.recv_timeout(Duration::from_secs(5)).unwrap());
        }
    }
}
