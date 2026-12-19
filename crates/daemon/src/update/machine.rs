//! What the second unit asks of the machine: the state of the daemon unit, a restart of it, the
//! boot clock and the start of the machine. [`Systemd`] asks systemd on its private socket
//! (`systemctl`, `AF_UNIX` only: the unit has no network); a test gives its own machine.

use std::process::Command;
use std::time::Duration;

use super::layout::DAEMON_UNIT;
use super::trial::View;

/// The time between two looks at the daemon unit (U3: 0.2 s).
pub const LOOK: Duration = Duration::from_millis(200);

/// The machine of the second unit. Each method is one fact or one act; none fails, because the
/// second unit decides from its own state on disk and a lost act is seen at the next look.
pub trait Machine {
    /// `InvocationID`, `ActiveState`, `SubState` and `Result` of the daemon unit.
    fn show(&mut self) -> View;
    /// `systemctl reset-failed`, then a restart that does not wait (ROL-030).
    fn restart(&mut self);
    /// Whether the machine is shutting down: a stop then is not a stop by a person.
    fn shutting_down(&mut self) -> bool;
    /// The time on the boot clock in ms, and the identifier of this start of the machine.
    fn clock(&mut self) -> (u64, String);
    /// Seconds since the Unix epoch, for the time of a result.
    fn wall(&mut self) -> i64;
    /// Waits [`LOOK`].
    fn pause(&mut self);
    /// Tells systemd that the decision after a start of the machine is made (`READY=1`).
    fn ready(&mut self);
}

/// The real machine.
pub struct Systemd;

const SYSTEMCTL: &str = "/usr/bin/systemctl";

fn systemctl(args: &[&str]) -> Option<String> {
    let output = Command::new(SYSTEMCTL)
        .arg("--no-ask-password")
        .args(args)
        .env_clear()
        .output()
        .ok()?;
    String::from_utf8(output.stdout).ok()
}

impl Machine for Systemd {
    fn show(&mut self) -> View {
        let properties = "--property=InvocationID,ActiveState,SubState,Result";
        View::parse(&systemctl(&["show", DAEMON_UNIT, properties]).unwrap_or_default())
    }

    fn restart(&mut self) {
        systemctl(&["reset-failed", DAEMON_UNIT]);
        systemctl(&["restart", "--no-block", DAEMON_UNIT]);
    }

    fn shutting_down(&mut self) -> bool {
        systemctl(&["is-system-running"]).is_some_and(|state| state.trim() == "stopping")
    }

    fn clock(&mut self) -> (u64, String) {
        let now = nix::time::clock_gettime(nix::time::ClockId::CLOCK_BOOTTIME).map_or(0, |time| {
            let seconds = u64::try_from(time.tv_sec()).unwrap_or(0);
            let parts = u64::try_from(time.tv_nsec()).unwrap_or(0) / 1_000_000;
            seconds.saturating_mul(1000).saturating_add(parts)
        });
        let boot = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").unwrap_or_default();
        (now, boot.trim().to_owned())
    }

    fn wall(&mut self) -> i64 {
        chrono::Utc::now().timestamp()
    }

    fn pause(&mut self) {
        std::thread::sleep(LOOK);
    }

    fn ready(&mut self) {
        notify_ready();
    }
}

/// `READY=1` to the socket of `NOTIFY_SOCKET`; nothing when systemd did not start this process.
fn notify_ready() {
    use std::os::linux::net::SocketAddrExt as _;
    use std::os::unix::net::{SocketAddr, UnixDatagram};
    let Some(address) = std::env::var_os("NOTIFY_SOCKET") else {
        return;
    };
    let address = address.to_string_lossy().into_owned();
    let target = match address.strip_prefix('@') {
        Some(name) => SocketAddr::from_abstract_name(name.as_bytes()),
        None => SocketAddr::from_pathname(&address),
    };
    if let (Ok(target), Ok(socket)) = (target, UnixDatagram::unbound()) {
        let _ = socket.send_to_addr(b"READY=1", &target);
    }
}
