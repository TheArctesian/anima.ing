//! The native job of a Mac (PRO-011, PRO-022 to PRO-024, PRO-064, PRO-068; Section 4.3 of the W2
//! record, R-467): the fixed names of the build user and its folders, the steps of a runner on a
//! Mac, the sandbox profile that is the second wall around the build user, and the rules of the
//! firewall that keep a job on the public internet. Text only: the jobs program of the Mac writes
//! and runs it.

use std::{
    fmt::{self, Write as _},
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
    path::{Path, PathBuf},
};

use uuid::Uuid;

use super::{socket::Steps, steps};

#[cfg(test)]
mod tests;

/// The user of macOS that exists only for native jobs (PRO-022): a hidden role account with a
/// group of its own, so that it is not in the group of the person (PRO-068).
pub const BUILD_USER: &str = "_animabuild";

/// The folder of the jobs program, owned by root. The build user can pass through it, not write it.
pub const ROOT: &str = "/private/var/anima-jobs";

/// The one fixed parent of each job folder (PRO-068).
pub const JOBS: &str = "/private/var/anima-jobs/jobs";

/// The home folder of the build user, made empty again after each job (PRO-068).
pub const HOME: &str = "/private/var/anima-jobs/home";

/// The socket of the jobs program of a Mac.
pub const SOCKET: &str = "/private/var/run/anima-jobs/jobs.sock";

/// The settings of the jobs program. Root writes them in the admin step `anima-daemon jobs on`;
/// they are the setting "native jobs" of PRO-024, which the hub cannot set.
pub const SETTINGS: &str = "/private/etc/anima/jobs.json";

/// The anchor of the firewall (`pf`) that holds the network rule of the build user (PRO-064).
/// The `pf.conf` of macOS evaluates each anchor below `com.apple/`.
pub const ANCHOR: &str = "com.apple/250.AnimaJobs";

/// The table of the addresses that a job must not reach.
pub const TABLE: &str = "anima_jobs_denied";

/// The Docker sockets of a Mac; a job never connects to one (PRO-067).
pub const DOCKER_SOCKETS: [&str; 2] = ["/private/var/run/docker.sock", "/var/run/docker.sock"];

/// The folders that each profile hides (PRO-022): the home folders of the people, also by the
/// path of the data volume, and the other volumes, whose files macOS may give to each user.
pub const HIDDEN: [&str; 3] = ["/Users", "/System/Volumes/Data/Users", "/Volumes"];

/// The programs that a job finds, in this order. The folders of Homebrew are readable by each user.
pub const PATH: &str = "/usr/bin:/bin:/usr/sbin:/sbin:/opt/homebrew/bin:/usr/local/bin";

/// Each range that a job must not reach (PRO-064): loopback, the private ranges, link-local, the
/// shared range of carrier networks and of the VPN, the ranges that are not addresses of a host,
/// and their IPv6 forms with the IPv4 addresses in IPv6.
pub const DENIED_RANGES: [&str; 14] = [
    "0.0.0.0/8",
    "10.0.0.0/8",
    "100.64.0.0/10",
    "127.0.0.0/8",
    "169.254.0.0/16",
    "172.16.0.0/12",
    "192.168.0.0/16",
    "224.0.0.0/4",
    "240.0.0.0/4",
    "::1/128",
    "::ffff:0:0/96",
    "fc00::/7",
    "fe80::/10",
    "ff00::/8",
];

/// The runner program of GitHub Actions on a Mac (K10 Section 6.2): the same steps as in a
/// container, with the program of macOS, `shasum` and the job folder in `ANIMA_WORK`. The JIT
/// configuration goes to the runner in its environment, never on a command line (W1-P2).
pub const RUNNER: &str = r#"set -eu
cd "$ANIMA_WORK"
url="https://github.com/actions/runner/releases/download/v${ANIMA_RUNNER_VERSION}/actions-runner-osx-${ANIMA_RUNNER_ARCH}-${ANIMA_RUNNER_VERSION}.tar.gz"
echo "anima: get the runner program ${ANIMA_RUNNER_VERSION}"
curl -fsSL --proto '=https' --max-time 600 -o runner.tar.gz "$url" || exit 10
echo "${ANIMA_RUNNER_SHA256}  runner.tar.gz" | shasum -a 256 -c - >/dev/null 2>&1 || exit 11
mkdir runner
tar -xzf runner.tar.gz -C runner || exit 10
rm -f runner.tar.gz
ACTIONS_RUNNER_INPUT_JITCONFIG="$(cat "$ANIMA_WORK/.anima/secrets/jit_config")"
export ACTIONS_RUNNER_INPUT_JITCONFIG
rm -f "$ANIMA_WORK/.anima/secrets/jit_config"
echo "anima: start the runner program"
cd runner
exec ./run.sh
"#;

/// The text of the steps of a Mac and their variables, after the same checks as in a container;
/// `None` when a value does not hold or GitHub has no runner program for this architecture.
#[must_use]
pub fn steps_of(
    steps: &Steps,
    architecture: &str,
) -> Option<(&'static str, Vec<(&'static str, String)>)> {
    let (_, environment) = steps::of(steps, architecture)?;
    Some((RUNNER, environment))
}

/// The name of the job folder of one attempt below [`JOBS`].
#[must_use]
pub fn folder_name(id: Uuid, attempt: u32) -> String {
    format!("{}-{attempt}", id.simple())
}

/// Whether `name` is a name that [`folder_name`] makes: the clean-up removes only such folders.
#[must_use]
pub fn is_folder_name(name: &str) -> bool {
    let Some((id, attempt)) = name.split_once('-') else {
        return false;
    };
    id.len() == 32
        && id.bytes().all(|b| b.is_ascii_hexdigit())
        && !attempt.is_empty()
        && attempt.parse::<u32>().is_ok()
        && !attempt.starts_with('+')
}

/// An address or a network that a job must not reach besides [`DENIED_RANGES`]: an address of the
/// hub, or an address of the Mac and the network of its interface (PRO-064).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Network {
    address: IpAddr,
    prefix: u8,
}

impl Network {
    /// The network of `address` with a prefix of `prefix` bits; the bits of the host are cleared.
    #[must_use]
    pub fn new(address: IpAddr, prefix: u8) -> Self {
        match address {
            IpAddr::V4(v4) => {
                let prefix = prefix.min(32);
                let mask = u32::MAX.checked_shl(32 - u32::from(prefix)).unwrap_or(0);
                let address = IpAddr::V4(Ipv4Addr::from(u32::from(v4) & mask));
                Self { address, prefix }
            }
            IpAddr::V6(v6) => {
                let prefix = prefix.min(128);
                let mask = u128::MAX.checked_shl(128 - u32::from(prefix)).unwrap_or(0);
                let address = IpAddr::V6(Ipv6Addr::from(u128::from(v6) & mask));
                Self { address, prefix }
            }
        }
    }

    /// The one address `address`.
    #[must_use]
    pub const fn host(address: IpAddr) -> Self {
        let prefix = if address.is_ipv4() { 32 } else { 128 };
        Self { address, prefix }
    }

    /// The first address of the network.
    #[must_use]
    pub const fn address(&self) -> IpAddr {
        self.address
    }

    /// Whether the network is one address.
    #[must_use]
    pub const fn is_host(&self) -> bool {
        self.prefix == if self.address.is_ipv4() { 32 } else { 128 }
    }
}

impl fmt::Display for Network {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.address, self.prefix)
    }
}

/// What the profile of one job lets through and hides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Walls {
    /// The job folder: the job reads and writes here.
    pub job: PathBuf,
    /// The folders where the build user writes besides the job folder: its home folder and its
    /// temporary folders, which the clean-up empties.
    pub writable: Vec<PathBuf>,
    /// The folders that a job must not read: the home folders of the people, the folder of the
    /// daemon.
    pub hidden: Vec<PathBuf>,
    /// The sockets that a job must not connect to.
    pub sockets: Vec<PathBuf>,
}

/// A path that a profile can hold: absolute, real (the caller gives the path with each link
/// resolved, as the sandbox matches the real path), and with no character that ends a string of
/// the profile.
fn quoted(path: &Path) -> Option<String> {
    let text = path.to_str()?;
    let holds = path.is_absolute()
        && text.len() > 1
        && !text
            .chars()
            .any(|character| character == '"' || character == '\\' || character.is_control());
    holds.then(|| format!("\"{text}\""))
}

/// A rule that matches each path below `path` and never `path` itself, so that a job cannot remove
/// the folder or put a link in its place: the clean-up of root empties it later. Only the letters,
/// digits and `/._+-` of the paths of macOS may be in it.
fn below(path: &Path) -> Option<String> {
    let text = path.to_str()?;
    let holds = path.is_absolute()
        && text.len() > 1
        && !text.ends_with('/')
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"/._+-".contains(&byte));
    let pattern: String = text
        .chars()
        .map(|character| match character {
            '.' | '+' => format!("[{character}]"),
            _ => character.to_string(),
        })
        .collect();
    holds.then(|| format!(" (regex #\"^{pattern}/\")"))
}

/// The sandbox profile of a job (Section 3.1 of the W2 record, measured): each read is permitted
/// but of the hidden folders and of `/Users`; each write is denied but in the job folder and the
/// writable folders, below each writable folder and never at it; no connection to a Docker socket
/// or to the loopback address. The last rule
/// that matches wins. `None` when a path cannot go in a profile.
#[must_use]
pub fn profile(walls: &Walls) -> Option<String> {
    let mut text = String::from("(version 1)\n(allow default)\n");
    let hidden = HIDDEN
        .iter()
        .map(Path::new)
        .chain(walls.hidden.iter().map(PathBuf::as_path))
        .map(|path| quoted(path).map(|path| format!(" (subpath {path})")))
        .collect::<Option<String>>()?;
    let _ = writeln!(text, "(deny file-read*{hidden})");
    let job = quoted(&walls.job)?;
    let _ = writeln!(text, "(allow file-read* (subpath {job}))");
    let below = walls
        .writable
        .iter()
        .map(|path| below(path))
        .collect::<Option<String>>()?;
    let writable = format!(" (subpath {job}){below}");
    text.push_str("(deny file-write*)\n");
    let _ = writeln!(
        text,
        "(allow file-write*{writable} (literal \"/dev/null\") (literal \"/dev/zero\") (literal \"/dev/tty\") (literal \"/dev/dtracehelper\") (regex #\"^/dev/fd/\"))"
    );
    let sockets = DOCKER_SOCKETS
        .iter()
        .map(Path::new)
        .chain(walls.sockets.iter().map(PathBuf::as_path))
        .map(|path| quoted(path).map(|path| format!(" (remote unix-socket (path-literal {path}))")))
        .collect::<Option<String>>()?;
    let _ = writeln!(text, "(deny network-outbound{sockets})");
    text.push_str("(deny network-outbound (remote ip \"localhost:*\"))\n");
    Some(text)
}

/// The rules of [`ANCHOR`] for the build user `uid` (PRO-064): each packet of a socket of that
/// user to a denied range or to a network of `blocked` is refused at once, so that the program
/// gets an error and does not wait, and no connection from a different computer reaches a socket
/// of that user.
#[must_use]
pub fn anchor(uid: u32, blocked: &[Network]) -> String {
    let mut addresses: Vec<String> = DENIED_RANGES
        .iter()
        .map(|range| (*range).to_owned())
        .collect();
    addresses.extend(blocked.iter().map(ToString::to_string));
    format!(
        "table <{TABLE}> const {{ {} }}\nblock return out quick proto {{ tcp udp }} from any to <{TABLE}> user {uid}\nblock return in quick proto tcp from any to any user {uid} flags S/SA\n",
        addresses.join(", ")
    )
}
