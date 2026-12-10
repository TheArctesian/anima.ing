//! The daemon of the computer of a one-click hub (R-782, task TH220): `anima-local-hub` names
//! the folder where the daemon of the same person on the same computer keeps its enrolment.
//! Set means that the node of this computer serves the place "the hub"; the hub then starts no
//! run on a runner of its own.

use std::{collections::BTreeMap, path::PathBuf};

use super::{
    Error,
    link::{HOSTED_CLOUD_KEY_FILE, LINK_SOCKET},
    optional_path, optional_root,
};

/// The socket of a runner of the hub (K12 Section 2.3); set: the hub has a runner of its own.
const RUNNER_SOCKET: &str = "ANIMA_RUNNER_SOCKET";

pub(super) const THIS_COMPUTER_DAEMON: &str = "ANIMA_THIS_COMPUTER_DAEMON";

pub(super) const THIS_COMPUTER_RULE: &str = "must be set only in the link mode of a hub that is \
     not hosted and has no runner: only the one-click hub has its runs on this computer (R-782)";

/// The folder of the daemon of this computer, or `None` when the variable is unset or empty.
///
/// # Errors
/// [`Error::ThisComputerNotOneClick`] outside the link mode, on a hosted hub or beside a runner;
/// the path errors of [`optional_root`].
pub(super) fn daemon_folder(env: &BTreeMap<String, String>) -> Result<Option<PathBuf>, Error> {
    let folder = optional_root(env, THIS_COMPUTER_DAEMON)?;
    let given = |name| optional_path(env, name).is_some();
    let one_click = given(LINK_SOCKET) && !given(HOSTED_CLOUD_KEY_FILE) && !given(RUNNER_SOCKET);
    if folder.is_some() && !one_click {
        return Err(Error::ThisComputerNotOneClick);
    }
    Ok(folder)
}

#[cfg(test)]
mod tests {
    use super::super::{
        Error, from_env,
        tests::{env, host_path},
    };

    fn one_click(more: &[(&'static str, &str)]) -> std::collections::BTreeMap<String, String> {
        let socket = host_path("/run/anima/link.sock");
        let mut all = vec![("ANIMA_LINK_SOCKET", socket.as_str())];
        all.extend_from_slice(more);
        env(&all)
    }

    #[test]
    fn r782_a_one_click_hub_names_the_daemon_folder_of_its_computer() {
        let folder = host_path("/home/person/.config/anima-daemon");
        let config = from_env(&one_click(&[(
            "ANIMA_THIS_COMPUTER_DAEMON",
            folder.as_str(),
        )]))
        .unwrap();
        assert_eq!(
            config.this_computer_daemon.as_deref(),
            Some(std::path::Path::new(&folder))
        );
        assert_eq!(
            from_env(&one_click(&[])).unwrap().this_computer_daemon,
            None
        );
    }

    #[test]
    fn r782_only_the_one_click_hub_takes_the_daemon_of_its_computer() {
        let folder = host_path("/home/person/.config/anima-daemon");
        let socket = host_path("/run/anima-runner/runner.sock");
        let token = host_path("/run/secrets/runner_token");
        let server = env(&[("ANIMA_THIS_COMPUTER_DAEMON", folder.as_str())]);
        assert!(matches!(
            from_env(&server),
            Err(Error::ThisComputerNotOneClick)
        ));
        let runner = one_click(&[
            ("ANIMA_THIS_COMPUTER_DAEMON", folder.as_str()),
            ("ANIMA_RUNNER_SOCKET", socket.as_str()),
            ("ANIMA_RUNNER_UID", "10003"),
            ("ANIMA_RUNNER_TOKEN_FILE", token.as_str()),
        ]);
        assert!(matches!(
            from_env(&runner),
            Err(Error::ThisComputerNotOneClick)
        ));
        let relative = one_click(&[("ANIMA_THIS_COMPUTER_DAEMON", "anima-daemon")]);
        assert!(from_env(&relative).is_err());
    }
}
