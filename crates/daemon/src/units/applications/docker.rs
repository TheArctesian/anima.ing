//! The Docker engine on a Linux machine that has none: the packages of the distribution itself, or
//! of Docker for Debian 12, which the package manager checks. Each other system gets no guess: the person installs Docker.

use std::time::Duration;

use super::{Programs, SYSTEMCTL};
use crate::units::step::Step;

const DNF: &str = "/usr/bin/dnf";
const KEYS: &str = "/etc/apt/keyrings";
const KEY: &str = "/etc/apt/keyrings/anima-docker.asc";
const SOURCE_FILE: &str = "/etc/apt/sources.list.d/anima-docker.list";
const SOURCE: &str = "printf '%s\\n' 'deb [signed-by=/etc/apt/keyrings/anima-docker.asc] https://download.docker.com/linux/debian bookworm stable' > /etc/apt/sources.list.d/anima-docker.list";
/// A source whose packages do not install stops each later update of the computer, so it goes.
const OF_ANIMA: &[&str] = &[SOURCE_FILE, KEY];

/// A new server often runs its own updates in its first minutes.
const LOCK: &str = "DPkg::Lock::Timeout=600";
/// [`LOCK`] does not cover the lock of the lists, so `update` runs again for five minutes.
const LISTS_WAIT: &[Duration] = &[Duration::from_secs(10); 30];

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
    Arch,
    Bazzite,
}

impl Packages {
    /// The packages for the system that `os_release` describes. A system whose files are an image
    /// (`image_based`) needs an explicit deployment strategy.
    #[must_use]
    pub fn of(os_release: &str, image_based: bool) -> Option<Self> {
        let value = |name: &str| {
            os_release
                .lines()
                .find_map(|line| line.strip_prefix(name)?.strip_prefix('='))
                .unwrap_or_default()
                .trim_matches('"')
        };
        if image_based {
            return (value("ID") == "bazzite").then_some(Self::Bazzite);
        }
        let ubuntu = value("ID_LIKE").split_whitespace().any(|id| id == "ubuntu");
        match value("ID") {
            "ubuntu" => Some(Self::Ubuntu),
            "debian" => match value("VERSION_ID").parse::<u32>() {
                Ok(..=11) => None,
                Ok(12) => Some(Self::Debian12),
                Ok(_) | Err(_) => Some(Self::Debian),
            },
            "arch" | "omarchy" => Some(Self::Arch),
            "fedora" => Some(Self::Fedora),
            _ if ubuntu => Some(Self::Ubuntu),
            _ => None,
        }
    }

    #[must_use]
    pub const fn programs(self) -> Programs {
        match self {
            Self::Arch => Programs {
                compose: "/usr/lib/docker/cli-plugins/docker-compose",
                ..PROGRAMS
            },
            _ => PROGRAMS,
        }
    }

    /// The commands, as root, that install the packages and start the engine, now and at each
    /// start. `has_source`: this system already gets packages from the repository of Docker, and a
    /// second entry with a different key would stop apt.
    #[must_use]
    pub fn install_steps(self, has_source: bool) -> Vec<Step> {
        let mut steps = match self {
            Self::Ubuntu => vec![update(), install(&["docker.io", "docker-compose-v2"])],
            Self::Debian => vec![
                update(),
                install(&["docker.io", "docker-cli", "docker-compose"]),
            ],
            Self::Debian12 if has_source => vec![update(), install(OF_DOCKER)],
            Self::Debian12 => with_the_source_of_docker(),
            // Keep any pending OS update. Never apply it live or force a restart.
            Self::Bazzite => {
                return vec![Step::new(
                    "/usr/bin/rpm-ostree",
                    &[
                        "install",
                        "--idempotent",
                        "--allow-inactive",
                        "moby-engine",
                        "docker-cli",
                        "docker-compose",
                    ],
                )];
            }
            Self::Arch => vec![Step::new(
                "/usr/bin/pacman",
                &["-S", "--needed", "--noconfirm", "docker", "docker-compose"],
            )],
            Self::Fedora => vec![Step::new(
                DNF,
                &["install", "-y", "moby-engine", "docker-compose"],
            )],
        };
        steps.push(start_step());
        steps
    }
}

const OF_DOCKER: &[&str] = &[
    "docker-ce",
    "docker-ce-cli",
    "containerd.io",
    "docker-compose-plugin",
];

fn apt(args: &[&str]) -> Step {
    let mut step = Step::new(
        "/usr/bin/env",
        &[
            "DEBIAN_FRONTEND=noninteractive",
            "/usr/bin/apt-get",
            "-o",
            LOCK,
        ],
    );
    step.args.extend(args.iter().map(|arg| (*arg).to_owned()));
    step
}

fn update() -> Step {
    let mut step = apt(&["update"]);
    step.retries = LISTS_WAIT;
    step
}

fn install(packages: &[&str]) -> Step {
    apt(&[&["install", "-y"], packages].concat())
}

fn with_the_source_of_docker() -> Vec<Step> {
    let mut steps = vec![update(), install(&["ca-certificates", "curl"])];
    let from_docker = [
        Step::new("/usr/bin/install", &["-d", "-m", "0755", KEYS]),
        Step::new(
            "/usr/bin/curl",
            &[
                "-fsSL",
                "--proto",
                "=https",
                "--retry",
                "3",
                "-o",
                KEY,
                "https://download.docker.com/linux/debian/gpg",
            ],
        ),
        Step::new("/usr/bin/chmod", &["0644", KEY]),
        Step::new("/bin/sh", &["-c", SOURCE]),
        update(),
        install(OF_DOCKER),
    ];
    steps.extend(from_docker.map(|step| Step {
        undo: OF_ANIMA,
        ..step
    }));
    steps
}

/// Whether one of the source files of apt, `texts`, has an entry of the repository of Docker that
/// is on.
#[must_use]
pub fn has_source(texts: &[String]) -> bool {
    texts.iter().any(|text| {
        let mut lines = text.lines().map(str::trim);
        let off = lines
            .clone()
            .any(|line| line.to_ascii_lowercase().replace(' ', "") == "enabled:no");
        !off && lines.any(|line| !line.starts_with('#') && line.contains("download.docker.com"))
    })
}

/// The command that starts an installed engine, now and at each start of the machine.
#[must_use]
pub fn start_step() -> Step {
    Step::new(SYSTEMCTL, &["enable", "--now", "docker.service"])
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
    fn h346_only_the_bazzite_image_stages_packages_for_the_next_boot() {
        assert_eq!(Packages::of("ID=bazzite", false), None);
        let image = Packages::of("ID=\"bazzite\"\nID_LIKE=fedora", true).unwrap();
        assert_eq!(image, Packages::Bazzite);
        let steps = image.install_steps(false);
        assert_eq!(steps.len(), 1);
        assert_eq!(steps[0].program, "/usr/bin/rpm-ostree");
        assert_eq!(
            steps[0].args,
            [
                "install",
                "--idempotent",
                "--allow-inactive",
                "moby-engine",
                "docker-cli",
                "docker-compose"
            ]
        );
        assert_eq!(Packages::of("ID=omarchy", false), Some(Packages::Arch));
        assert_eq!(
            Packages::Arch.programs().compose,
            "/usr/lib/docker/cli-plugins/docker-compose"
        );
    }

    #[test]
    fn the_engine_starts_after_its_packages_and_apt_waits_for_its_locks() {
        for packages in [
            Packages::Ubuntu,
            Packages::Debian,
            Packages::Debian12,
            Packages::Fedora,
            Packages::Arch,
        ] {
            let steps = packages.install_steps(false);
            let last = steps.last().expect("a step");
            assert_eq!(last.args, ["enable", "--now", "docker.service"]);
            for step in steps.iter().filter(|step| step.program == "/usr/bin/env") {
                assert!(step.args.contains(&LOCK.to_owned()));
                let updates = step.args.last().is_some_and(|arg| arg == "update");
                assert_eq!(updates, !step.retries.is_empty());
            }
        }
    }

    #[test]
    fn debian_12_adds_no_second_source_of_docker_and_takes_back_its_own_after_a_failure() {
        let text = |text: &str| vec![text.to_owned()];
        assert!(has_source(&text(
            "deb [signed-by=/usr/share/keyrings/docker.gpg] https://download.docker.com/linux/debian bookworm stable\n"
        )));
        assert!(has_source(&text(
            "Types: deb\nURIs: https://download.docker.com/linux/debian\n"
        )));
        assert!(!has_source(&text("# deb https://download.docker.com/x\n")));
        assert!(!has_source(&text(
            "Enabled: no\nURIs: https://download.docker.com/linux/debian\n"
        )));

        let writes = |steps: &[Step]| {
            steps
                .iter()
                .any(|step| step.args.iter().any(|arg| arg == SOURCE))
        };
        assert!(!writes(&Packages::Debian12.install_steps(true)));
        let steps = Packages::Debian12.install_steps(false);
        assert!(writes(&steps));
        let wrote = steps
            .iter()
            .position(|step| step.args.iter().any(|arg| arg == KEY))
            .expect("the key");
        let (engine, before) = steps.split_last().expect("a step");
        assert!(before[wrote..].iter().all(|step| step.undo == OF_ANIMA));
        assert!(
            engine.undo.is_empty(),
            "the packages are there: they need their source"
        );
    }
}
