#![cfg_attr(windows, windows_subsystem = "windows")]

#[path = "cli/entries.rs"]
mod entries;
#[path = "cli/holder_mode.rs"]
mod holder_mode;
#[path = "cli/logging.rs"]
mod logging;
#[cfg(target_os = "linux")]
#[path = "cli/stdio.rs"]
mod stdio;
#[path = "cli/thread_commands.rs"]
mod thread_commands;

use std::io::IsTerminal as _;
use std::process::ExitCode;

use anima_daemon::cli::{self, CliError, CodeSource, Command};
use anima_daemon::config::home::Home;
#[cfg(unix)]
use anima_daemon::config::private_file;
#[path = "cli/enroll.rs"]
mod enroll;
use anima_daemon::keys::{self, store::KeyStore};
use anima_daemon::readers::Platform;
use anima_daemon::sign_ins::switch::turn_and_say as sign_in_switch;
use anima_daemon::token_store::TokenStore;
use anima_daemon::units::install::Host;
use anima_daemon::units::step::{STEP_DEADLINE, run_step};
use anima_daemon::units::{self, plan::Target};
use anima_daemon::{remote_code::start_here, report, runtime, work_switch};
use enroll::enrol;
use thread_commands::{serves_a_person, threads};
use zeroize::Zeroizing;

fn main() -> ExitCode {
    // The second unit of ROL-015 (`anima-daemon update`) runs first and never returns.
    #[cfg(target_os = "linux")]
    anima_daemon::update::unit::dispatch();
    #[cfg(target_os = "linux")]
    if let Some(status) = anima_daemon::screen_sharing::wayvnc::exec_mode() {
        return status;
    }
    #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
    let args = match holder_mode::prepared_args() {
        Ok(Some(args)) => args,
        Ok(None) => return ExitCode::SUCCESS,
        Err(error) => return failure(&error),
    };
    #[cfg(not(all(target_os = "linux", target_pointer_width = "64")))]
    let args: Vec<_> = std::env::args().skip(1).collect();
    #[cfg(unix)]
    if args.first().map(String::as_str) == Some("local-thread-mcp") {
        return anima_daemon::threads::thread_mcp::run(&args[1..]);
    }
    anima_daemon::readers::mobile::dispatch();
    // The fixed modes run before any runtime or thread; each never returns.
    #[cfg(unix)]
    anima_daemon::model::modes::dispatch();
    let artifact_stdio = cfg!(target_os = "linux")
        && matches!(
            std::env::args().nth(1).as_deref(),
            Some("source-artifact" | "screen-sharing-host")
        );
    match tokio::runtime::Runtime::new() {
        Ok(runtime) => {
            let status = runtime.block_on(daemon(args));
            if artifact_stdio {
                // A timed-out stdin/stdout operation can leave a blocking I/O task.
                runtime.shutdown_background();
            }
            status
        }
        Err(error) => failure(&error),
    }
}

async fn daemon(args: Vec<String>) -> ExitCode {
    if let Some(status) = entries::internal(&args).await {
        return status;
    }
    #[cfg(windows)]
    let _ = anima_windows::console::attach_parent();
    let command = match cli::parse(args) {
        Ok(command) => command,
        Err(error) => return usage(&error),
    };
    #[cfg(target_os = "linux")]
    if let Some(status) = stdio::local_stream(&command).await {
        return status;
    }
    if matches!(command, Command::Version) {
        println!("{}", cli::version_line());
        // HMD-055 parses all of stdout as a single version line.
        if let Some(revision) = option_env!("ANIMA_DAEMON_COMMIT") {
            eprintln!("source revision {revision}");
        }
        return ExitCode::SUCCESS;
    }
    logging::start();
    if let Some(result) = holder_mode::run(&command).await {
        return result;
    }
    let home = match Home::locate(
        |name| std::env::var(name).ok(),
        Platform::current() == Platform::Macos,
    ) {
        Ok(home) => home,
        Err(error) => return failure(&error),
    };
    dispatch(command, home).await
}

async fn dispatch(command: Command, home: Home) -> ExitCode {
    match command {
        Command::Run { hosted_hub } => run(&home, hosted_hub).await,
        Command::ProviderTools(value) => {
            done(anima_daemon::provider_install::reconcile(&home, Some(&value)).await)
        }
        Command::Threads => Box::pin(threads(home.dir().to_owned())).await,
        #[cfg(target_os = "linux")]
        Command::WorkspaceAuthCodex | Command::WorkspaceAuthClaude | Command::SourceArtifact => {
            ExitCode::FAILURE
        }
        Command::Enrol {
            code,
            hub,
            remote_code,
        } => enrol(code, hub, &home, remote_code).await,
        Command::Install { target } => install(target, &home),
        Command::Uninstall => uninstall(&home),
        Command::Stop => stop_unit(),
        Command::Work { on } => done(work_switch::turn_and_say(&home, on)),
        Command::WorkRepositories(entries) => work_switch::set_repositories(&home, &entries),
        #[cfg(unix)]
        Command::ShareModels(on) => done(start_here::share_models(&home, on)),
        Command::ThreadsHere { on } => done(start_here::turn_and_say(&home, on)),
        Command::ThreadsFolders(folders) => done(start_here::set_folders_and_say(&home, &folders)),
        Command::SignIns { program, allow } => done(sign_in_switch(&home, program, allow)),
        #[cfg(windows)]
        Command::Jobs { .. } | Command::Applications(_) | Command::ShareModels(_) => {
            eprintln!("This Windows daemon supports personal Code sessions only.");
            ExitCode::FAILURE
        }
        #[cfg(unix)]
        Command::Jobs { on } => units::turn_jobs(on, &home),
        #[cfg(unix)]
        Command::Applications(ask) => units::turn_applications(ask),
        Command::KeyRead { name } => key_read(&name, &home),
        Command::Holder { .. } | Command::HolderPublicRoot(_) | Command::Version => {
            ExitCode::FAILURE
        }
        Command::KeyForget => done(KeyStore::open(&home).forget()),
        #[cfg(target_os = "linux")]
        Command::ScreenSharing(turn) => entries::screen_sharing(turn).await,
    }
}

/// `anima-daemon key read <name>`: the value to standard output, never to a terminal.
fn key_read(name: &str, home: &Home) -> ExitCode {
    let mut out = std::io::stdout().lock();
    let to_terminal = out.is_terminal();
    let asked = (name, chrono::Utc::now());
    match keys::read(&KeyStore::open(home), asked, (&mut out, to_terminal)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => failure(&error),
    }
}

fn install(target: Target, home: &Home) -> ExitCode {
    let program = match std::env::current_exe() {
        Ok(program) => program,
        Err(error) => return failure(&error),
    };
    let host = Host {
        platform: Platform::current(),
        #[cfg(unix)]
        uid: match private_file::running_user() {
            Ok(uid) => uid,
            Err(error) => return failure(&error),
        },
        program: &program,
        home,
        now: chrono::Utc::now(),
    };
    let env = |name: &str| std::env::var(name).ok();
    match units::install::install(target, &host, env, |step| run_step(step, STEP_DEADLINE)) {
        Ok(file) => {
            eprintln!("Installed {} and started the daemon.", file.display());
            units::launcher_after_install(&host)
                .map_or_else(|error| failure(&error), |()| ExitCode::SUCCESS)
        }
        Err(error) => failure(&error),
    }
}

/// HMD-056.
#[cfg(unix)]
fn uninstall(home: &Home) -> ExitCode {
    use anima_daemon::units::removal::{self, Leaving, UninstallError};
    let uid = match private_file::running_user() {
        Ok(uid) => uid,
        Err(error) => return failure(&error),
    };
    let user = Leaving {
        platform: Platform::current(),
        uid,
    };
    let env = |name: &str| std::env::var(name).ok();
    // The key cache holds the values, so it goes even when the token delete fails (K-E5
    // Section 2.1).
    let forget = || -> Result<(), UninstallError> {
        let keys = KeyStore::open(home).forget();
        TokenStore::open(home).forget()?;
        keys.map_err(UninstallError::from)
    };
    match removal::uninstall(user, env, |step| run_step(step, STEP_DEADLINE), forget) {
        Ok(done) if done.was_installed => {
            eprintln!("Removed {} and the daemon's token.", done.file.display());
        }
        Ok(_) => {
            eprintln!("No unit of the daemon was installed; its token is gone.");
        }
        Err(error) => return failure(&error),
    }
    units::launcher_after_uninstall(uid)
        .map_or_else(|error| failure(&error), |()| ExitCode::SUCCESS)
}

/// HMD-055: the unit's file and the token stay.
#[cfg(unix)]
fn stop_unit() -> ExitCode {
    match anima_daemon::units::removal::stop_here() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => failure(&error),
    }
}

#[cfg(windows)]
fn stop_unit() -> ExitCode {
    eprintln!("`anima-daemon stop` is not built for Windows yet");
    ExitCode::FAILURE
}

#[cfg(windows)]
fn uninstall(_home: &Home) -> ExitCode {
    eprintln!("`anima-daemon uninstall` is not built for Windows yet");
    ExitCode::FAILURE
}

/// The buffers of `rpassword` and `StdinLock` are not wiped; the process is short-lived (LOG-007).
fn read_code() -> Result<daemon_core::wire::EnrolmentCode, CliError> {
    #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
    if let Some(code) = anima_daemon::linux_role::take_enrol_code() {
        return Ok(code);
    }
    if std::io::stdin().is_terminal() {
        eprint!("Enrolment code: ");
        let line = Zeroizing::new(rpassword::read_password().map_err(|_| CliError::NotACode)?);
        cli::code_from_line(&line)
    } else {
        cli::read_code(std::io::stdin().lock())
    }
}

#[cfg(unix)]
async fn stop() {
    use tokio::signal::unix::{SignalKind, signal};
    let Ok(mut terminate) = signal(SignalKind::terminate()) else {
        tokio::signal::ctrl_c().await.ok();
        return;
    };
    tokio::select! {
        _ = terminate.recv() => {}
        _ = tokio::signal::ctrl_c() => {}
    }
}

fn usage(error: &CliError) -> ExitCode {
    eprintln!("{error}");
    ExitCode::from(2)
}

fn failure(error: &dyn std::error::Error) -> ExitCode {
    eprintln!("{error}");
    ExitCode::FAILURE
}

/// Success, or the error on standard error.
fn done<E: std::error::Error>(result: Result<(), E>) -> ExitCode {
    result.map_or_else(|error| failure(&error), |()| ExitCode::SUCCESS)
}

#[cfg(windows)]
async fn stop() {
    let _ = tokio::signal::ctrl_c().await;
}

/// The system unit and a hosted hub start no agent (THR-128).
async fn run(home: &Home, hosted_hub: Option<std::path::PathBuf>) -> ExitCode {
    // SF-259: a newer unit restarts this daemon here. The daemon of a hosted hub has no unit.
    #[cfg(unix)]
    if hosted_hub.is_none() {
        units::refresh::at_start(home);
    }
    let personal = hosted_hub.is_none() && serves_a_person(home.dir());
    let repair = personal.then(|| {
        let local = Home::at(home.dir().to_owned());
        tokio::spawn(async move {
            loop {
                if !serves_a_person(local.dir()) {
                    break;
                }
                let _ = anima_daemon::provider_install::reconcile(&local, None).await;
                tokio::time::sleep(std::time::Duration::from_mins(5)).await;
            }
        })
    });
    let runner = personal.then(|| tokio::spawn(threads(home.dir().to_owned())));
    let outcome = match runtime::run(home, hosted_hub, stop()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            report::run_ended(&error);
            failure(&error)
        }
    };
    if let Some(task) = repair {
        task.abort();
    }
    if let Some(runner) = runner {
        runner.abort();
    }
    outcome
}
