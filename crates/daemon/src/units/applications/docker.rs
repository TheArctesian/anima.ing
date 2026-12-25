//! The Docker engine on a Linux machine that has none: the packages of the distribution itself, or
//! of Docker for Debian 12, which the package manager checks. Each other system gets no guess: the person installs Docker.

use std::time::Duration;

use super::{Programs, SYSTEMCTL, words};
use crate::units::launcher::{Elevation, step};
use crate::units::step::Step;

const ENV: &str = "/usr/bin/env";
const DNF: &str = "/usr/bin/dnf";
const KEY: &str = "/etc/apt/keyrings/docker.asc";
const SOURCE: &str = "printf '%s\\n' 'deb [signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/debian bookworm stable' > /etc/apt/sources.list.d/docker.list";
const PATIENCE: Duration = Duration::from_mins(30);

/// Where the packages of [`Packages`] put the two programs (read in Ubuntu 24.04, Debian 13 and
/// Fedora 43).
pub const PROGRAMS: Programs = Programs {
    docker: "/usr/bin/docker",
    compose: "/usr/libexec/docker/cli-plugins/docker-compose",
};

/// The packages of Docker in a distribution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Packages {
    Ubuntu,
    Debian,
    /// The packages of Docker: Debian 12 itself has only the first version of Compose.
    Debian12,
    Fedora,
}

impl Packages {
    /// The packages for the system that `os_release` describes. A system whose files are an image
    /// (`image_based`) takes no package.
    #[must_use]
    pub fn of(os_release: &str, image_based: bool) -> Option<Self> {
        if image_based {
            return None;
        }
        let value = |name: &str| {
            os_release
                .lines()
                .find_map(|line| line.strip_prefix(name)?.strip_prefix('='))
                .unwrap_or_default()
                .trim_matches('"')
        };
        let ubuntu = value("ID_LIKE").split_whitespace().any(|id| id == "ubuntu");
        match value("ID") {
            "ubuntu" => Some(Self::Ubuntu),
            "debian" => match value("VERSION_ID").parse::<u32>() {
                Ok(..=11) => None,
                Ok(12) => Some(Self::Debian12),
                Ok(_) | Err(_) => Some(Self::Debian),
            },
            "fedora" => Some(Self::Fedora),
            _ if ubuntu => Some(Self::Ubuntu),
            _ => None,
        }
    }

    /// The commands that install the packages and start the engine, now and at each start.
    #[must_use]
    pub fn install_steps(self, elevation: Elevation) -> Vec<Step> {
        let apt = |args: &[&str]| {
            let mut all = words(&["DEBIAN_FRONTEND=noninteractive", "/usr/bin/apt-get"]);
            all.extend(words(args));
            step(elevation, ENV, all)
        };
        let mut steps = match self {
            Self::Ubuntu => vec![
                apt(&["update"]),
                apt(&["install", "-y", "docker.io", "docker-compose-v2"]),
            ],
            Self::Debian => vec![
                apt(&["update"]),
                apt(&["install", "-y", "docker.io", "docker-cli", "docker-compose"]),
            ],
            Self::Debian12 => vec![
                step(
                    elevation,
                    "/usr/bin/install",
                    words(&["-d", "-m", "0755", "/etc/apt/keyrings"]),
                ),
                apt(&["update"]),
                apt(&["install", "-y", "ca-certificates", "curl"]),
                step(
                    elevation,
                    "/usr/bin/curl",
                    words(&[
                        "-fsSL",
                        "--proto",
                        "=https",
                        "--retry",
                        "3",
                        "-o",
                        KEY,
                        "https://download.docker.com/linux/debian/gpg",
                    ]),
                ),
                step(elevation, "/usr/bin/chmod", words(&["0644", KEY])),
                step(elevation, "/bin/sh", words(&["-c", SOURCE])),
                apt(&["update"]),
                apt(&[
                    "install",
                    "-y",
                    "docker-ce",
                    "docker-ce-cli",
                    "containerd.io",
                    "docker-compose-plugin",
                ]),
            ],
            Self::Fedora => vec![step(
                elevation,
                DNF,
                words(&["install", "-y", "moby-engine", "docker-compose"]),
            )],
        };
        for one in &mut steps {
            one.patience = Some(PATIENCE);
        }
        steps.push(start_step(elevation));
        steps
    }
}

/// The command that starts an installed engine, now and at each start of the machine.
#[must_use]
pub fn start_step(elevation: Elevation) -> Step {
    step(
        elevation,
        SYSTEMCTL,
        words(&["enable", "--now", "docker.service"]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_system_gets_its_own_packages_and_an_unknown_one_gets_none() {
        let of = |text: &str| Packages::of(text, false);
        assert_eq!(of("ID=ubuntu\nID_LIKE=debian\n"), Some(Packages::Ubuntu));
        assert_eq!(
            of("ID=pop\nID_LIKE=\"ubuntu debian\"\n"),
            Some(Packages::Ubuntu)
        );
        assert_eq!(of("ID=debian\n"), Some(Packages::Debian));
        let debian = |version| of(&format!("ID=debian\nVERSION_ID=\"{version}\"\n"));
        assert_eq!(debian(11), None);
        assert_eq!(debian(12), Some(Packages::Debian12));
        assert_eq!(debian(13), Some(Packages::Debian));
        assert_eq!(of("ID=fedora\n"), Some(Packages::Fedora));
        assert_eq!(of("ID=\"rhel\"\nID_LIKE=\"fedora\"\n"), None);
        assert_eq!(of(""), None);
        assert_eq!(Packages::of("ID=fedora\n", true), None);
    }

    #[test]
    fn the_engine_starts_after_its_packages() {
        for packages in [
            Packages::Ubuntu,
            Packages::Debian,
            Packages::Debian12,
            Packages::Fedora,
        ] {
            let steps = packages.install_steps(Elevation::Root);
            let last = steps.last().expect("a step");
            assert_eq!(last.args, ["enable", "--now", "docker.service"]);
            assert!(
                steps
                    .iter()
                    .rev()
                    .skip(1)
                    .all(|step| step.patience.is_some())
            );
        }
    }
}
