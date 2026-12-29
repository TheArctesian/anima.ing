//! The unit files that keep the daemon running, and their install (MET-019, D-10).
//! The systemd files end in `.unit` because the name rules ban `service`; `install` writes them
//! as `anima-daemon.service`.

#[cfg(target_os = "linux")]
pub mod applications;
pub mod folders;
pub mod install;
#[cfg(target_os = "linux")]
pub mod jobs;
#[cfg(target_os = "linux")]
pub mod launcher;
pub mod mac_applications;
pub mod native_jobs;
pub mod plan;
pub mod ready;
pub mod refresh;
pub mod removal;
pub mod render;
#[path = "units/step/root_shell.rs"]
pub mod root_shell;
mod sandbox;
pub mod session;
#[path = "units/step/staged.rs"]
pub mod staged;
pub mod step;
pub mod token_file;
pub(crate) mod trust;
#[cfg(test)]
mod trust_cases;

pub const SYSTEMD_USER: &str = include_str!("../units/anima-daemon.user.unit");

pub const SYSTEMD_SYSTEM: &str = include_str!("../units/anima-daemon.system.unit");

pub const LAUNCH_AGENT: &str = include_str!("../units/ing.anima.daemon.plist");

/// `anima-daemon applications` (task H32): Linux and macOS, where the applications program runs.
/// In the terminal the result or the error is on standard error; for the desktop application,
/// one word is on standard output.
pub fn turn_applications(ask: crate::cli::Applications) -> std::process::ExitCode {
    #[cfg(target_os = "linux")]
    let result = {
        use crate::cli::Applications;
        use applications::offer;
        match ask {
            Applications::Turn { on, dialog: false } => offer::turn_and_say(on),
            Applications::SetUp => offer::set_up_and_say(),
            Applications::SetUpFor(uid) => offer::set_up_for_and_say(uid),
            Applications::Turn { on, dialog: true } => {
                println!("{}", offer::turn_and_answer(on));
                Ok(())
            }
            Applications::State => {
                println!("{}", if offer::is_on() { "on" } else { "off" });
                Ok(())
            }
        }
    };
    #[cfg(target_os = "macos")]
    let result = {
        use crate::cli::Applications;
        use mac_applications::offer;
        match ask {
            Applications::Turn { on, dialog: false } => offer::turn_and_say(on),
            Applications::SetUp => offer::set_up_and_say(),
            Applications::SetUpFor(_) => Err(offer::Error::ServerOnly),
            Applications::Turn { on, dialog: true } => {
                println!("{}", offer::turn_and_answer(on));
                Ok(())
            }
            Applications::State => {
                println!("{}", if offer::is_on() { "on" } else { "off" });
                Ok(())
            }
        }
    };
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    let result: Result<(), &str> = {
        let _ = ask;
        Err("`anima-daemon applications` is built for Linux and macOS only")
    };
    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}

/// `anima-daemon jobs` (task W4 of the projects and builds plan): Linux and macOS, where the jobs
/// program runs. The result or the error is on standard error.
pub fn turn_jobs(on: bool, home: &crate::config::home::Home) -> std::process::ExitCode {
    #[cfg(target_os = "linux")]
    let result = jobs::offer::turn_and_say(on, home);
    #[cfg(target_os = "macos")]
    let result = native_jobs::offer::turn_and_say(on, home.dir());
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    let result: Result<(), &str> = {
        let _ = (on, home);
        Err("`anima-daemon jobs` is built for Linux and macOS only")
    };
    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}

/// Why the admin step of the model launcher did not complete; it cannot fail off Linux.
#[cfg(target_os = "linux")]
pub type LauncherError = launcher::offer::OfferError;
/// Why the admin step of the model launcher did not complete; it cannot fail off Linux.
#[cfg(not(target_os = "linux"))]
pub type LauncherError = std::convert::Infallible;

/// The setup of hosting after `install`, when it is asked for in a terminal. Its result is on
/// standard error.
pub fn hosting_after_install(asked: bool) {
    if asked && std::io::IsTerminal::is_terminal(&std::io::stdin()) {
        // The daemon runs already: a computer that cannot host is still a device.
        let _ = turn_applications(crate::cli::Applications::SetUp);
    }
}

/// The admin step of the model launcher after `install` (L1-6c): Linux only, where `AppArmor`
/// restricts user namespaces and the launcher beside the program of `host` is not installed.
///
/// # Errors
/// [`LauncherError`] when the launcher file is missing or a command fails.
#[cfg_attr(not(target_os = "linux"), must_use)]
pub fn launcher_after_install(host: &install::Host<'_>) -> Result<(), LauncherError> {
    #[cfg(target_os = "linux")]
    {
        let program = host
            .program
            .canonicalize()
            .unwrap_or_else(|_| host.program.to_owned());
        launcher::offer::install_and_say(&program, host.uid)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = host;
        Ok(())
    }
}

/// The removal of the model launcher in `anima-daemon uninstall` by the user `uid` (L1-6c):
/// Linux only, when it is installed.
///
/// # Errors
/// [`LauncherError`] when a command fails.
#[cfg_attr(not(target_os = "linux"), must_use)]
pub fn launcher_after_uninstall(uid: u32) -> Result<(), LauncherError> {
    #[cfg(target_os = "linux")]
    {
        launcher::offer::uninstall_and_say(uid)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = uid;
        Ok(())
    }
}
