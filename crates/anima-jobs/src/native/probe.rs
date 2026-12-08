//! The proof that the walls of the build user hold before a job starts (PRO-022, PRO-064): a
//! process of the build user, with no sandbox profile, must fail to list each hidden folder, and a
//! datagram of it to an address of each denied range, to each address of the hub and to each
//! address of the Mac must fail at once, which only the rule of the firewall gives for the loopback address. Else the daemon
//! refuses each item with `no_isolation`.

use std::{
    ffi::OsString,
    fs, io,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket},
    path::Path,
    process::{ExitCode, Stdio},
    time::Duration,
};

use daemon_core::work::native::Network;
use rustix::io::Errno;
use tokio::process::Command;

use super::Context;

/// An address in each range that the rule denies.
pub const DENIED: [IpAddr; 8] = [
    IpAddr::V4(Ipv4Addr::LOCALHOST),
    IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)),
    IpAddr::V4(Ipv4Addr::new(172, 16, 0, 1)),
    IpAddr::V4(Ipv4Addr::new(192, 168, 0, 1)),
    IpAddr::V4(Ipv4Addr::new(169, 254, 169, 254)),
    IpAddr::V4(Ipv4Addr::new(100, 64, 0, 1)),
    IpAddr::V6(Ipv6Addr::LOCALHOST),
    IpAddr::V6(Ipv6Addr::new(0xfd00, 0, 0, 0, 0, 0, 0, 1)),
];

/// The discard port: nothing answers, and a datagram that the rule lets through is lost.
const DISCARD: u16 = 9;

/// The longest run of the probe.
const PROBE_WAIT: Duration = Duration::from_secs(30);

/// The word between the hidden folders and the addresses on the command line of the probe.
const ADDRESSES: &str = "--";

/// Whether the walls hold, measured by a process of the build user.
pub async fn holds(context: &Context, blocked: &[Network]) -> bool {
    let hosts = blocked
        .iter()
        .filter(|network| network.is_host())
        .map(Network::address);
    let mut probe = context.user.command(&context.program.to_string_lossy());
    probe
        .arg("probe")
        .args(&context.hidden)
        .arg(ADDRESSES)
        .args(
            DENIED
                .into_iter()
                .chain(hosts)
                .map(|address| address.to_string()),
        )
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut probe = Command::from(probe);
    probe.kill_on_drop(true);
    tokio::time::timeout(PROBE_WAIT, probe.status())
        .await
        .is_ok_and(|status| status.is_ok_and(|status| status.success()))
}

/// The probe in the process of the build user: success when each hidden folder and each address is
/// denied. Each argument comes from the program itself.
pub fn run(arguments: &[OsString]) -> ExitCode {
    let split = arguments
        .iter()
        .position(|argument| argument == ADDRESSES)
        .unwrap_or(arguments.len());
    let (hidden, addresses) = arguments.split_at(split);
    let folders_hidden = hidden.iter().all(|path| is_hidden(Path::new(path)));
    let addresses_denied = addresses.iter().skip(1).all(|text| {
        text.to_str()
            .and_then(|text| text.parse::<IpAddr>().ok())
            .is_some_and(denied)
    });
    if folders_hidden && addresses_denied && !hidden.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// True when the folder cannot be listed for want of the right; a folder that does not exist is
/// no proof.
fn is_hidden(path: &Path) -> bool {
    matches!(fs::read_dir(path), Err(error) if error.kind() == io::ErrorKind::PermissionDenied)
}

/// True when the firewall refuses the datagram at once. macOS says "no route to the host" for a
/// packet that `pf` drops; the loopback address always has a route, so it proves the rule. A
/// machine with no IPv6 cannot reach an IPv6 address at all, which holds as well.
fn denied(address: IpAddr) -> bool {
    let local: SocketAddr = match address {
        IpAddr::V4(_) => (Ipv4Addr::UNSPECIFIED, 0).into(),
        IpAddr::V6(_) => (Ipv6Addr::UNSPECIFIED, 0).into(),
    };
    let refused = |error: &io::Error| {
        let errno = Errno::from_io_error(error);
        let by_rule = [Errno::HOSTUNREACH, Errno::ACCESS, Errno::PERM];
        let no_ipv6 = [Errno::AFNOSUPPORT, Errno::NETUNREACH, Errno::ADDRNOTAVAIL];
        errno.is_some_and(|errno| {
            by_rule.contains(&errno) || (address.is_ipv6() && no_ipv6.contains(&errno))
        })
    };
    match UdpSocket::bind(local) {
        Err(error) => address.is_ipv6() && refused(&error),
        Ok(socket) => socket
            .send_to(&[0], (address, DISCARD))
            .map_or_else(|error| refused(&error), |_| false),
    }
}
