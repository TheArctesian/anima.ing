//! The settings of the runner (K12 Section 2.3), read from a map of the environment so that the
//! rule is pure. The token is a file (SEC-004); its value never enters the configuration.

use std::{collections::BTreeMap, net::SocketAddr, path::PathBuf};

/// The users of K12 Section 2.2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Users {
    /// The user of the hub, the only peer that the supervisor talks to.
    pub hub: u32,
    pub supervisor: u32,
    pub install: u32,
    /// The user of a sign-in of the hub itself (K12 Section 8.4).
    pub login: u32,
    /// The user of slot 0; slot `n` is this + `n`.
    pub first_run: u32,
}

impl Users {
    pub const K12: Self = Self {
        hub: 10_001,
        supervisor: 10_003,
        install: 10_004,
        login: 10_005,
        first_run: 10_100,
    };
}

/// The largest count of slots (K12 Section 9).
pub const MOST_SLOTS: u32 = 64;

/// The targets of the egress probe besides the gateway (K12 Section 2.4): the cloud metadata, and
/// an address of `100.64.0.0/10` and of `10.0.0.0/8` that no host holds.
pub const PROBES: [&str; 3] = [
    "169.254.169.254:80",
    "100.127.255.254:443",
    "10.255.255.254:443",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub hub_socket: PathBuf,
    pub token_file: PathBuf,
    pub slots: u32,
    pub run_disk_mib: u64,
    pub probes: Vec<SocketAddr>,
    /// The volume of the runner: `programs/`, `work/` and the mark of life.
    pub data: PathBuf,
    /// The memory file system of the homes.
    pub runs: PathBuf,
    pub users: Users,
}

/// A setting that is missing or wrong. It names the variable, never its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    #[error("{0} is not set")]
    Missing(&'static str),
    #[error("{0} is not valid")]
    Invalid(&'static str),
}

fn absolute(
    env: &BTreeMap<String, String>,
    name: &'static str,
    default: Option<&str>,
) -> Result<PathBuf, ConfigError> {
    let value = env
        .get(name)
        .map(String::as_str)
        .filter(|value| !value.is_empty())
        .or(default);
    let path = PathBuf::from(value.ok_or(ConfigError::Missing(name))?);
    if path.is_absolute() {
        Ok(path)
    } else {
        Err(ConfigError::Invalid(name))
    }
}

/// `4g`, `512m` or a count of MiB.
fn mebibytes(text: &str) -> Option<u64> {
    let text = text.trim().to_ascii_lowercase();
    let (figure, scale) = match text.strip_suffix('g') {
        Some(figure) => (figure, 1024),
        None => (text.strip_suffix('m').unwrap_or(&text), 1),
    };
    figure
        .parse::<u64>()
        .ok()
        .filter(|mib| *mib > 0)?
        .checked_mul(scale)
}

/// The configuration from the environment of the process.
///
/// # Errors
/// [`ConfigError`] for a missing or wrong variable.
pub fn from_env(env: &BTreeMap<String, String>) -> Result<Config, ConfigError> {
    let mut users = Users::K12;
    if let Some(uid) = env.get("ANIMA_RUNNER_HUB_UID") {
        users.hub = uid
            .parse::<u32>()
            .ok()
            .filter(|id| *id > 0 && *id < users.supervisor)
            .ok_or(ConfigError::Invalid("ANIMA_RUNNER_HUB_UID"))?;
    }
    let slots = match env.get("ANIMA_RUNNER_SLOTS") {
        None => 2,
        Some(text) => text
            .parse::<u32>()
            .ok()
            .filter(|slots| (1..=MOST_SLOTS).contains(slots))
            .ok_or(ConfigError::Invalid("ANIMA_RUNNER_SLOTS"))?,
    };
    let run_disk_mib = env
        .get("ANIMA_RUNNER_RUN_DISK")
        .map_or(Some(4096), |text| mebibytes(text))
        .ok_or(ConfigError::Invalid("ANIMA_RUNNER_RUN_DISK"))?;
    let probes = env
        .get("ANIMA_RUNNER_PROBES")
        .map_or_else(|| PROBES.join(","), Clone::clone)
        .split(',')
        .filter(|target| !target.trim().is_empty())
        .map(|target| target.trim().parse::<SocketAddr>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| ConfigError::Invalid("ANIMA_RUNNER_PROBES"))?;
    Ok(Config {
        hub_socket: absolute(env, "ANIMA_RUNNER_HUB_SOCKET", None)?,
        token_file: absolute(env, "ANIMA_RUNNER_TOKEN_FILE", None)?,
        slots,
        run_disk_mib,
        probes,
        data: absolute(env, "ANIMA_RUNNER_DATA", Some("/var/lib/anima-runner"))?,
        runs: absolute(env, "ANIMA_RUNNER_RUNS", Some("/runs"))?,
        users,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect()
    }

    const BASE: [(&str, &str); 2] = [
        ("ANIMA_RUNNER_HUB_SOCKET", "/run/anima-runner/runner.sock"),
        ("ANIMA_RUNNER_TOKEN_FILE", "/run/secrets/runner_token"),
    ];

    #[test]
    fn k12_2_3_the_defaults_are_two_slots_four_gib_and_the_three_probes() {
        let config = from_env(&env(&BASE)).expect("a configuration");
        assert_eq!((config.slots, config.run_disk_mib), (2, 4096));
        assert_eq!(config.probes.len(), 3);
        assert_eq!(config.runs, PathBuf::from("/runs"));
        assert_eq!(config.users.first_run, 10_100);
    }

    #[test]
    fn hosted_peers_cannot_be_root_or_a_runner_user() {
        for (uid, valid) in [
            ("989", true),
            ("0", false),
            ("10003", false),
            ("10100", false),
            ("not-a-uid", false),
        ] {
            let mut pairs = BASE.to_vec();
            pairs.push(("ANIMA_RUNNER_HUB_UID", uid));
            assert_eq!(from_env(&env(&pairs)).is_ok(), valid);
        }
    }

    #[test]
    fn k12_9_slots_are_one_to_sixty_four() {
        for (slots, valid) in [
            ("0", false),
            ("1", true),
            ("64", true),
            ("65", false),
            ("x", false),
        ] {
            let mut pairs = BASE.to_vec();
            pairs.push(("ANIMA_RUNNER_SLOTS", slots));
            assert_eq!(from_env(&env(&pairs)).is_ok(), valid, "{slots}");
        }
    }

    #[test]
    fn k12_2_3_the_socket_and_the_token_file_are_absolute_and_required() {
        assert_eq!(
            from_env(&env(&BASE[..1])),
            Err(ConfigError::Missing("ANIMA_RUNNER_TOKEN_FILE"))
        );
        let relative = [BASE[0], ("ANIMA_RUNNER_TOKEN_FILE", "runner_token")];
        assert_eq!(
            from_env(&env(&relative)),
            Err(ConfigError::Invalid("ANIMA_RUNNER_TOKEN_FILE"))
        );
    }

    #[test]
    fn k12_7_5_the_disk_of_a_run_reads_gib_and_mib() {
        assert_eq!(mebibytes("4g"), Some(4096));
        assert_eq!(mebibytes("512M"), Some(512));
        assert_eq!(mebibytes("0"), None);
        assert_eq!(mebibytes("-1g"), None);
    }
}
