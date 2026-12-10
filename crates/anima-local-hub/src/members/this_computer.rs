//! The daemon of this computer, which runs the hub's agent work on the one-click hub (R-782,
//! task TH220). The hub is told the daemon's folder and reads its enrolment there. Pure.

use std::path::{Path, PathBuf};

/// What the hub reads: the folder of the daemon of this computer.
pub(super) const THIS_COMPUTER_DAEMON: &str = "ANIMA_THIS_COMPUTER_DAEMON";

/// The folder of the daemon of the same person, as `anima-daemon` finds it
/// (`crates/daemon/src/config/home.rs`): `ANIMA_DAEMON_HOME`, else the folder of the system.
/// `None` on Windows, or when no absolute folder follows from the environment.
#[must_use]
pub fn this_computer_daemon(env: impl Fn(&str) -> Option<String>, macos: bool) -> Option<PathBuf> {
    if cfg!(windows) {
        return None;
    }
    let given = |name: &str| env(name).filter(|value| Path::new(value).is_absolute());
    let folder = if let Some(set) = given("ANIMA_DAEMON_HOME") {
        PathBuf::from(set)
    } else if macos {
        Path::new(&given("HOME")?).join("Library/Application Support/anima-daemon")
    } else if let Some(config) = given("XDG_CONFIG_HOME") {
        Path::new(&config).join("anima-daemon")
    } else {
        Path::new(&given("HOME")?).join(".config/anima-daemon")
    };
    Some(folder)
}

#[cfg(all(test, unix))]
mod tests {
    use std::path::PathBuf;

    use super::this_computer_daemon;

    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
        }
    }

    #[test]
    fn r782_the_hub_is_told_the_folder_where_the_daemon_of_the_person_keeps_its_enrolment() {
        let home = env(&[("HOME", "/Users/person")]);
        assert_eq!(
            this_computer_daemon(&home, true),
            Some(PathBuf::from(
                "/Users/person/Library/Application Support/anima-daemon"
            ))
        );
        assert_eq!(
            this_computer_daemon(&home, false),
            Some(PathBuf::from("/Users/person/.config/anima-daemon"))
        );
        let xdg = env(&[
            ("HOME", "/home/person"),
            ("XDG_CONFIG_HOME", "/home/person/cfg"),
        ]);
        assert_eq!(
            this_computer_daemon(&xdg, false),
            Some(PathBuf::from("/home/person/cfg/anima-daemon"))
        );
        let set = env(&[
            ("HOME", "/home/person"),
            ("ANIMA_DAEMON_HOME", "/srv/daemon"),
        ]);
        assert_eq!(
            this_computer_daemon(&set, true),
            Some(PathBuf::from("/srv/daemon"))
        );
        let relative = env(&[("HOME", "home"), ("XDG_CONFIG_HOME", "")]);
        assert_eq!(this_computer_daemon(&relative, false), None);
        assert_eq!(this_computer_daemon(env(&[]), false), None);
    }
}
