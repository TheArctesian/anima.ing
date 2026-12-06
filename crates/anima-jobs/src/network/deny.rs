//! The request of the jobs program for its network rule, and the root step that sets the rule
//! (R-NEW-jobspublic). The program runs as the user of the jobs and cannot change its own unit, so
//! it writes the addresses to a file in its runtime folder; a path unit starts the root step, which
//! takes only public addresses from that file. The program can add to the rule, never remove from it:
//! the fixed ranges, the addresses of the hub in the settings and the addresses of the computer that
//! the step reads itself are always in it.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read as _, Write as _},
    net::IpAddr,
    os::unix::fs::OpenOptionsExt as _,
    path::Path,
    process::Command,
};

use nix::fcntl::OFlag;

use super::addresses::{self, is_public};
use crate::unit::setup::next_to;

/// The unit whose rule the step sets.
pub const UNIT: &str = "anima-jobs.service";

/// The fixed ranges of the rule, as in the unit file: loopback, link-local, multicast, the private
/// ranges, the range of carrier networks and of the VPN, and the unique local IPv6 range (PRO-064).
pub const RANGES: &str =
    "localhost link-local multicast 10.0.0.0/8 172.16.0.0/12 192.168.0.0/16 100.64.0.0/10 fc00::/7";

/// The most addresses that the step takes from a request.
pub const MOST: usize = 16;

/// The largest request that the step reads.
const MOST_BYTES: u64 = 4096;

const SYSTEMCTL: &str = "/usr/bin/systemctl";

/// The text of a request: one address on each line.
#[must_use]
pub fn request_text(addresses: &[IpAddr]) -> String {
    let mut text = String::new();
    for address in addresses {
        text.push_str(&address.to_string());
        text.push('\n');
    }
    text
}

/// The public addresses of a request, at most [`MOST`]; each other line is left out.
#[must_use]
pub fn parse(text: &str) -> Vec<IpAddr> {
    text.lines()
        .filter_map(|line| line.trim().parse().ok())
        .filter(|address| is_public(*address))
        .take(MOST)
        .collect()
}

/// The value of `IPAddressDeny=` for the unit: the fixed ranges, then each network and each
/// address once.
#[must_use]
pub fn rule(addresses: &[IpAddr], networks: &[String]) -> String {
    let mut addresses: Vec<IpAddr> = addresses.to_vec();
    addresses.sort_unstable();
    addresses.dedup();
    let mut networks: Vec<&String> = networks.iter().collect();
    networks.sort_unstable();
    networks.dedup();
    let mut rule = RANGES.to_owned();
    for entry in networks
        .into_iter()
        .cloned()
        .chain(addresses.iter().map(IpAddr::to_string))
    {
        rule.push(' ');
        rule.push_str(&entry);
    }
    rule
}

/// Writes the request of the jobs program, whole, in place of the one before it.
///
/// # Errors
/// When the file cannot be written.
pub fn ask(path: &Path, addresses: &[IpAddr]) -> io::Result<()> {
    let next = next_to(path);
    match fs::remove_file(&next) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o644)
        .open(&next)?;
    file.write_all(request_text(addresses).as_bytes())?;
    file.sync_all()?;
    fs::rename(&next, path)
}

/// Reads a request as root: a plain file only, never through a link and never a pipe that holds the
/// step, and at most [`MOST_BYTES`].
///
/// # Errors
/// When the file cannot be read or is not a plain file.
pub fn read_request(path: &Path) -> io::Result<String> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags((OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK).bits())
        .open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut text = String::new();
    File::take(file, MOST_BYTES).read_to_string(&mut text)?;
    Ok(text)
}

/// The root step: sets the rule of the unit, for this boot only, to the fixed ranges, the addresses
/// of the hub in the settings, the addresses of the computer with the networks of their interfaces,
/// and the public addresses of the request. A request that cannot be read adds nothing.
///
/// # Errors
/// When `systemctl` cannot run or refuses the rule.
pub fn set(hub: &[IpAddr], request: &Path) -> io::Result<()> {
    let asked = read_request(request).map_or_else(|_| Vec::new(), |text| parse(&text));
    let mut addresses: Vec<IpAddr> = hub.to_vec();
    addresses.extend(addresses::of_computer());
    addresses.extend(asked);
    let status = Command::new(SYSTEMCTL)
        .args(["set-property", "--runtime", UNIT, "IPAddressDeny="])
        .arg(format!(
            "IPAddressDeny={}",
            rule(&addresses, &addresses::networks_of_computer())
        ))
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "systemctl set-property ended with {status}"
        )))
    }
}
