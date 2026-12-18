//! `anima-local-hub`: wires the command line to the library and sets the exit code.
//! `install` refuses older programs unless `--step-back` is given; the application never gives it.
//! `run` prints `ready` when the hub serves; nothing it prints holds a secret (LOG-007).

#![cfg_attr(windows, windows_subsystem = "windows")]

mod arguments;

use std::io::Write as _;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::{ExitCode, Stdio};
use std::time::SystemTime;

use anima_database::Platform;
use anima_local_hub::account::{self, AccountError, Action, Name};
use anima_local_hub::group::{LIMITS, Plan};
use anima_local_hub::programs;
use anima_local_hub::root_copy::{self, RootCopyError};
use anima_local_hub::run::{self, Ended, RunError};
use anima_local_hub::state::{self, Status};
use anima_local_hub::units::install::{self, Request};
use anima_local_hub::units::listen::require_allowed;
use anima_local_hub::units::update;
use anima_local_hub::units::{STEP_LIMIT, run_step};
use anima_local_hub::{Carried, Folders, Pool, Stop, tell_the_daemon, this_computer_daemon};
use clap::Parser as _;

use arguments::{AccountVerb, Arguments, Command, Place, RunFiles};

/// Another copy runs the hub of this folder.
const EXIT_ANOTHER_COPY: u8 = 10;
/// `account`: the hub is not ready, so its database does not run.
const EXIT_NOT_READY: u8 = 20;

/// The default of K7; S5 owns this choice.
pub(crate) const LISTEN: &str = "127.0.0.1:8443";

type Failure = Box<dyn std::error::Error>;

fn main() -> ExitCode {
    #[cfg(windows)]
    let _ = anima_windows::console::attach_parent();
    let outcome = match Arguments::parse().command {
        Command::Run {
            place,
            listen,
            programs,
        } => serve(&place, listen, programs),
        Command::Install {
            place,
            tree,
            listen,
            step_back,
        } => install(&place, tree, listen, step_back),
        Command::Update { place, tree } => update(&place, tree),
        Command::Remove(place) => remove(&place),
        Command::Status(place) => status(&place),
        Command::Busy(place) => busy(&place),
        Command::Start(place) => start_or_stop(&place, true),
        Command::Stop(place) => start_or_stop(&place, false),
        Command::Copy { place, tree, to } => copy(&place, tree, &to),
        Command::CheckCopy { copy, tree } => check_copy(&copy, &tree),
        Command::Account { place, verb, name } => account(&place, verb, name),
    };
    match outcome {
        Ok(code) => code,
        Err(error) => {
            eprintln!("anima-local-hub: {error}");
            let runs = matches!(
                error.downcast_ref::<RootCopyError>(),
                Some(RootCopyError::HubRuns)
            );
            let code = if runs
                || matches!(
                    error.downcast_ref::<RunError>(),
                    Some(RunError::AnotherCopy)
                ) {
                EXIT_ANOTHER_COPY
            } else if matches!(
                error.downcast_ref::<AccountError>(),
                Some(AccountError::NotReady)
            ) {
                EXIT_NOT_READY
            } else {
                1
            };
            ExitCode::from(code)
        }
    }
}

/// NET-003: without TLS the hub listens on loopback only.
fn loopback(listen: SocketAddr) -> Result<SocketAddr, Failure> {
    if !listen.ip().is_loopback() {
        return Err("--listen must be a loopback address".into());
    }
    Ok(listen)
}

/// The daemon of this computer, told the hub's folders so that it walls them off each run
/// (R-782). A hosted hub has none. When the daemon cannot be told, the hub is not told of it
/// either and reports no runner: never a run on this computer with no wall.
fn one_click_daemon(pool: &Pool, folders: &Folders) -> Option<PathBuf> {
    if pool.cloud_key_file.is_some() {
        return None;
    }
    let daemon = this_computer_daemon(
        |name| std::env::var(name).ok(),
        matches!(Platform::HOST, Platform::MacOs),
    )?;
    match tell_the_daemon(&daemon, folders) {
        Ok(()) => Some(daemon),
        Err(error) => {
            eprintln!(
                "anima-local-hub: the daemon of this computer was not told the hub's folders: {error}"
            );
            None
        }
    }
}

fn serve(place: &Place, listen: SocketAddr, programs: RunFiles) -> Result<ExitCode, Failure> {
    let pool = programs.pool();
    let link_relay = programs.link_relay.clone();
    let relay_controller = programs.controller();
    let folders = place.folders()?;
    let this_computer = one_click_daemon(&pool, &folders);
    let plan = Plan {
        carried: programs.carried()?,
        folders,
        listen: loopback(listen)?,
        limits: LIMITS,
        clock: SystemTime::now,
        pool,
        link_relay,
        relay_controller,
        this_computer_daemon: this_computer,
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let ended = runtime.block_on(async {
        // Before the first member starts: a signal that comes during the start is kept.
        let stop = Stop::on_signals()?;
        let ready = || {
            // Nobody may read it: a closed output must not end a hub that serves.
            let mut output = std::io::stdout();
            let _ = writeln!(output, "ready").and_then(|()| output.flush());
        };
        Ok::<_, Failure>(run::run(&plan, stop, ready).await?)
    })?;
    Ok(match ended {
        Ended::Asked => ExitCode::SUCCESS,
        Ended::Failed => ExitCode::FAILURE,
    })
}

/// `systemctl --user` finds the user's systemd through the two session variables.
struct User {
    home: PathBuf,
    session: Vec<(&'static str, String)>,
}

impl User {
    fn current() -> Result<Self, Failure> {
        let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
            .map(PathBuf::from)
            .filter(|home| home.is_absolute())
            .ok_or("HOME is not set to an absolute path")?;
        let session = ["XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS"]
            .into_iter()
            .filter_map(|name| Some((name, std::env::var(name).ok()?)))
            .collect();
        Ok(Self { home, session })
    }

    fn request<'a>(&'a self, folders: &'a Folders, listen: Option<SocketAddr>) -> Request<'a> {
        Request {
            platform: Platform::HOST,
            #[cfg(unix)]
            uid: nix::unistd::Uid::effective().as_raw(),
            #[cfg(windows)]
            uid: 0, // Unix-only field; Windows checks the current SID and ACLs.
            home: &self.home,
            folders,
            listen,
            stop_limit: STEP_LIMIT,
            version: programs::version::THIS,
            step_back: false,
        }
    }
}

fn carried_by_application(tree: PathBuf) -> Result<Carried, Failure> {
    let program = std::env::current_exe()?;
    Ok(Carried::new(
        program.parent().unwrap_or(Path::new("/")).to_path_buf(),
        tree,
    ))
}

fn install(
    place: &Place,
    tree: PathBuf,
    listen: Option<SocketAddr>,
    step_back: bool,
) -> Result<ExitCode, Failure> {
    let (folders, user) = (place.folders()?, User::current()?);
    let listen = listen.map(require_allowed).transpose()?;
    let source = carried_by_application(tree)?;
    let request = Request {
        step_back,
        ..user.request(&folders, listen)
    };
    let file = install::install(&request, &source, |step| {
        run_step(step, &user.session, STEP_LIMIT)
    })?;
    println!("installed: {}", file.display());
    Ok(ExitCode::SUCCESS)
}

fn update(place: &Place, tree: PathBuf) -> Result<ExitCode, Failure> {
    let (folders, user) = (place.folders()?, User::current()?);
    let source = carried_by_application(tree)?;
    let outcome = update::update(&user.request(&folders, None), &source, |step| {
        run_step(step, &user.session, STEP_LIMIT)
    })?;
    if let Some(reason) = outcome.refusal() {
        eprintln!("anima-local-hub: not updated: {reason}");
    }
    println!("{}", outcome.json_line());
    Ok(ExitCode::SUCCESS)
}

fn remove(place: &Place) -> Result<ExitCode, Failure> {
    let (folders, user) = (place.folders()?, User::current()?);
    install::remove(&user.request(&folders, None), |step| {
        run_step(step, &user.session, STEP_LIMIT)
    })?;
    Ok(ExitCode::SUCCESS)
}

fn status(place: &Place) -> Result<ExitCode, Failure> {
    let (folders, user) = (place.folders()?, User::current()?);
    let status = Status {
        installed: install::is_installed(&user.request(&folders, None)),
        running: run::is_running(&folders),
        last: state::read(&folders.state_file()),
    };
    println!("{}", serde_json::to_string(&status)?);
    Ok(ExitCode::SUCCESS)
}

/// One JSON line of counts, or `null` when the hub does not run (UPD-003).
fn busy(place: &Place) -> Result<ExitCode, Failure> {
    let busy = anima_local_hub::busy::read(&place.folders()?)?;
    println!("{}", serde_json::to_string(&busy)?);
    Ok(ExitCode::SUCCESS)
}

/// One JSON line: how many entries and bytes the copy holds. No path and no content.
fn copy(place: &Place, tree: PathBuf, to: &Path) -> Result<ExitCode, Failure> {
    let made = root_copy::make(&carried_by_application(tree)?, &place.folders()?, to)?;
    println!("{}", serde_json::to_string(&made)?);
    Ok(ExitCode::SUCCESS)
}

fn check_copy(copy: &Path, tree: &Path) -> Result<ExitCode, Failure> {
    let sound = root_copy::check(tree, copy)?;
    println!("{}", serde_json::to_string(&sound)?);
    Ok(ExitCode::SUCCESS)
}

fn start_or_stop(place: &Place, start: bool) -> Result<ExitCode, Failure> {
    let (folders, user) = (place.folders()?, User::current()?);
    let request = user.request(&folders, None);
    let run = |step: &_| run_step(step, &user.session, STEP_LIMIT);
    if start {
        install::start(&request, run)?;
    } else {
        install::stop(&request, run)?;
    }
    Ok(ExitCode::SUCCESS)
}

/// Standard input and output carry the secrets, so they pass to the hub as they are.
/// On a failure only a fixed message is printed, never the hub's own text.
fn account(place: &Place, verb: AccountVerb, name: Option<Name>) -> Result<ExitCode, Failure> {
    let action = match (verb, name) {
        (AccountVerb::Status, None) => Action::Status,
        (AccountVerb::TotpNew, Some(name)) => Action::TotpNew(name),
        (AccountVerb::Create, Some(name)) => Action::Create(name),
        (AccountVerb::Status, Some(_)) => return Err("`account status` takes no name".into()),
        (_, None) => return Err("give the operator's name".into()),
    };
    let ended = account::run(
        &place.folders()?,
        &action,
        Stdio::inherit(),
        Stdio::inherit(),
    )?;
    if ended.success() {
        return Ok(ExitCode::SUCCESS);
    }
    let code = ended.code().and_then(|code| u8::try_from(code).ok());
    eprintln!(
        "anima-local-hub: the hub refused the account command (exit code {})",
        code.map_or_else(|| "none".to_owned(), |code| code.to_string())
    );
    Ok(ExitCode::from(code.filter(|&code| code != 0).unwrap_or(1)))
}
