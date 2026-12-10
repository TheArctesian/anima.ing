//! The settings of the runner of the hub (K12 Section 2.3, K7). An empty socket means no runner,
//! as `ANIMA_ROUTES_SOCKET`: the hub then shows `NOT_INSTALLED`. A deployment of Compose sets
//! all three. The token is read from its file at start (SEC-004); this holds only its path.

pub(super) mod this_computer;

use std::{collections::BTreeMap, path::PathBuf};

use super::{
    Error,
    paths::{optional_path, optional_socket},
};

/// The Unix socket that the hub serves for the runner; unset or empty: no runner.
const SOCKET: &str = "ANIMA_RUNNER_SOCKET";
/// The user of the runner's supervisor: the one peer that the socket admits (10003).
const UID: &str = "ANIMA_RUNNER_UID";
/// The file of the runner token, in the hub's own secret (`runner_token_hub`).
const TOKEN_FILE: &str = "ANIMA_RUNNER_TOKEN_FILE";

/// Where the hub meets its runner. `None` in [`super::Config::runner`] when no socket is set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Runner {
    pub socket: PathBuf,
    pub uid: u32,
    pub token_file: PathBuf,
}

/// # Errors
/// [`Error::Runner`] for a socket without a user ID or a token file, or a user ID that is not a
/// number above 0; the path errors for the socket and the token file.
pub(super) fn from_env(env: &BTreeMap<String, String>) -> Result<Option<Runner>, Error> {
    let Some(socket) = optional_socket(env, SOCKET)? else {
        return Ok(None);
    };
    let uid = env
        .get(UID)
        .and_then(|text| text.parse::<u32>().ok())
        .filter(|uid| *uid > 0)
        .ok_or(Error::Runner { variable: UID })?;
    let token_file = optional_path(env, TOKEN_FILE)
        .filter(|path| path.is_absolute())
        .ok_or(Error::Runner {
            variable: TOKEN_FILE,
        })?;
    Ok(Some(Runner {
        socket,
        uid,
        token_file,
    }))
}

#[cfg(test)]
mod tests {
    use super::super::{from_env, tests::env};

    const ALL: [(&str, &str); 3] = [
        ("ANIMA_RUNNER_SOCKET", "/run/anima-runner/runner.sock"),
        ("ANIMA_RUNNER_UID", "10003"),
        ("ANIMA_RUNNER_TOKEN_FILE", "/run/secrets/runner_token"),
    ];

    #[test]
    fn k12_2_3_no_socket_means_no_runner() {
        assert_eq!(from_env(&env(&[])).unwrap().runner, None);
        let empty = env(&[("ANIMA_RUNNER_SOCKET", "")]);
        assert_eq!(from_env(&empty).unwrap().runner, None);
    }

    #[test]
    fn k12_2_3_a_socket_needs_the_user_and_the_token_file() {
        let runner = from_env(&env(&ALL)).unwrap().runner.expect("a runner");
        assert_eq!(runner.uid, 10_003);
        for (left_out, _) in ALL.iter().enumerate().skip(1) {
            let pairs: Vec<_> = ALL
                .iter()
                .enumerate()
                .filter(|(at, _)| *at != left_out)
                .map(|(_, pair)| *pair)
                .collect();
            assert!(from_env(&env(&pairs)).is_err(), "{pairs:?}");
        }
        let root = [ALL[0], ("ANIMA_RUNNER_UID", "0"), ALL[2]];
        assert!(from_env(&env(&root)).is_err(), "never root");
        let relative = [ALL[0], ALL[1], ("ANIMA_RUNNER_TOKEN_FILE", "runner_token")];
        assert!(from_env(&env(&relative)).is_err());
    }
}
