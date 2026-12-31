//! `anima-runner`: the supervisor (no argument), the health check of the container (`health`),
//! and the helpers that the supervisor starts as a run user or the install user (`prepare`,
//! `clean`, `login-home`, `login-clean`, `read-sign-in`, `renew-token`, `stage`, and `credential` for git). Main wires; the rules are in the
//! library.

use std::{
    collections::BTreeMap,
    io::{Read as _, Write as _},
    path::{Path, PathBuf},
    process::ExitCode,
    sync::{Arc, Mutex},
};

use anima_runner::{
    children::Children,
    config::{self, Config},
    credential, health,
    install::{self, Installer},
    place::{self, Names},
    privilege::{self, Identity},
    supervisor::{self, Context, Host, Hub, Life, Logins, Runs, Vendor},
};
use anima_runner_channel::{
    admission::Need,
    message::{Program, Version},
    proof::Token,
};
use zeroize::Zeroizing;

fn program(word: &str) -> Option<Program> {
    Program::ALL
        .into_iter()
        .find(|program| program.as_str() == word)
}

/// The helper `credential`: the answer of git's credential protocol with the token of the home.
fn git_credential(operation: &str) -> Option<ExitCode> {
    let mut request = String::new();
    let home = PathBuf::from(std::env::var_os("HOME")?);
    std::io::stdin()
        .take(64 * 1024)
        .read_to_string(&mut request)
        .ok()?;
    let token = credential::token(&home).ok()?;
    if let Some(answer) = credential::answer(operation, &request, &token) {
        std::io::stdout().write_all(answer.as_bytes()).ok()?;
    }
    Some(ExitCode::SUCCESS)
}

/// The helper `read-sign-in`: the checked login file of a run on the output, and nothing else.
fn read_sign_in(program: Program, runs: &Path, home: &str) -> Option<ExitCode> {
    let bytes = place::read_sign_in(program, runs, home).ok()?;
    let mut output = std::io::stdout().lock();
    output.write_all(&bytes).ok()?;
    output.flush().ok()?;
    Some(ExitCode::SUCCESS)
}

/// The helper `renew-token`: the new git token of a run from the input into its home.
fn renew_token(runs: &Path, home: &str) -> Option<ExitCode> {
    place::renew_token(runs, home, &mut std::io::stdin()).ok()?;
    Some(ExitCode::SUCCESS)
}

/// The helpers of a sign-in of the hub (K12 Section 8.4): a home of its own, and its end.
fn login_helper(word: &str, arguments: &[String]) -> Option<ExitCode> {
    let argument = |at: usize| arguments.get(at).map(String::as_str);
    match word {
        "login-home" => {
            let home = place::login_home(program(argument(2)?)?, Path::new(argument(3)?)).ok()?;
            println!("{home}");
            Some(ExitCode::SUCCESS)
        }
        "login-clean" => {
            place::login_clean(Path::new(argument(2)?), argument(3)?).then_some(ExitCode::SUCCESS)
        }
        _ => None,
    }
}

fn helper(arguments: &[String]) -> Option<ExitCode> {
    let argument = |at: usize| arguments.get(at).map(String::as_str);
    match argument(1)? {
        "credential" => git_credential(argument(2)?),
        "prepare" => {
            let names = place::prepare(
                program(argument(2)?)?,
                Path::new(argument(3)?),
                Path::new(argument(4)?),
                &mut std::io::stdin(),
            )
            .ok()?;
            println!("{}\n{}", names.home, names.workspace);
            Some(ExitCode::SUCCESS)
        }
        "clean" => {
            let names = Names {
                home: argument(4)?.to_owned(),
                workspace: argument(5)?.to_owned(),
            };
            let deleted = place::clean(Path::new(argument(2)?), Path::new(argument(3)?), &names);
            Some(if deleted.home && deleted.workspace {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }
        "renew-token" => renew_token(Path::new(argument(2)?), argument(3)?),
        "read-sign-in" => read_sign_in(
            program(argument(2)?)?,
            Path::new(argument(3)?),
            argument(4)?,
        ),
        "stage" => {
            let sha256 = install::parse_sha256(argument(3)?)?;
            let script = install::read_script(&mut std::io::stdin()).ok()?;
            install::stage(Path::new(argument(2)?), &sha256, &script).ok()?;
            Some(ExitCode::SUCCESS)
        }
        "health" => {
            let volume = std::env::var_os("ANIMA_RUNNER_DATA")
                .map_or_else(|| PathBuf::from("/var/lib/anima-runner"), PathBuf::from);
            Some(if health::healthy(&volume) {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }
        word => login_helper(word, arguments),
    }
}

fn packages(data: &Path) -> Option<&'static [install::Recipe]> {
    let setting = std::env::var_os("ANIMA_RUNNER_PACKAGES");
    let name = match setting.as_ref() {
        Some(s) => Some(s.to_str()?),
        None => None,
    };
    install::packages::selected(name, data)
}

fn context(
    config: &Config,
    outbound: tokio::sync::mpsc::Sender<anima_runner_channel::message::from_runner::FromRunner>,
) -> Option<Context> {
    let children = Children {
        program: std::env::current_exe().ok()?,
        switch: true,
    };
    let record = Arc::new(Mutex::new(Runs::new(config.slots, Need::PLACEHOLDER)));
    let catalogue = packages(&config.data)?;
    let drive = Vendor {
        children: children.clone(),
        programs: config.data.join("programs"),
        catalogue,
        record: Arc::clone(&record),
        outbound: outbound.clone(),
    };
    let life = Life {
        children: children.clone(),
        runs_folder: config.runs.clone(),
        work_folder: config.data.join("work"),
        proc: PathBuf::from("/proc"),
        first_run: config.users.first_run,
        drive: Arc::new(drive),
        record,
        outbound: outbound.clone(),
        refresh_every: supervisor::life::REFRESH_EVERY,
    };
    let installer = Arc::new(Installer {
        children,
        user: Identity(config.users.install),
        programs: config.data.join("programs"),
        http: install::client().ok()?,
        catalogue,
        one: tokio::sync::Mutex::default(),
        proc: PathBuf::from("/proc"),
    });
    let logins = Logins::new(
        Arc::clone(&installer),
        Identity(config.users.login),
        config.runs.clone(),
        outbound.clone(),
    );
    Some(Context {
        life: Arc::new(life),
        survey: Arc::new(Host {
            volume: config.data.clone(),
            probes: config.probes.clone(),
        }),
        installs: supervisor::installing(&installer, outbound),
        installer,
        logins: Arc::new(logins),
        version: Version::new(env!("CARGO_PKG_VERSION"))?,
        data: config.data.clone(),
    })
}

/// The steps before the runtime: the settings, the change of user (on this one thread, before any
/// other starts) and the token from its file (SEC-004). The error names the step; it holds no
/// secret (LOG-007).
fn begin() -> Result<(Config, Token), String> {
    let env: BTreeMap<String, String> = std::env::vars()
        .filter(|(name, _)| name.starts_with("ANIMA_RUNNER_"))
        .collect();
    let config = config::from_env(&env).map_err(|error| format!("config: {error}"))?;
    privilege::become_supervisor(Identity(config.users.supervisor))
        .map_err(|error| format!("privilege: {error}"))?;
    let token = std::fs::read(&config.token_file)
        .ok()
        .map(Zeroizing::new)
        .and_then(|text| Token::from_file_text(&text).ok())
        .ok_or_else(|| "token: the file is missing or not valid".to_owned())?;
    Ok((config, token))
}

/// Serves the hub until SIGTERM.
async fn serve(config: Config, token: Token) -> ExitCode {
    let (outbound, inbound) = tokio::sync::mpsc::channel(supervisor::session::QUEUE);
    health::withdraw(&config.data);
    let Some(context) = context(&config, outbound) else {
        return ExitCode::FAILURE;
    };
    let (stop, stopped) = tokio::sync::watch::channel(false);
    tokio::spawn(async move {
        if let Ok(mut terminate) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            terminate.recv().await;
        }
        stop.send_replace(true);
    });
    let hub = Hub {
        socket: config.hub_socket.clone(),
        user: config.users.hub,
        token,
    };
    supervisor::supervise(hub, context, inbound, stopped).await;
    ExitCode::SUCCESS
}

fn supervise() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_env("ANIMA_LOG")
                .unwrap_or_else(|_| "info".into()),
        )
        .init();
    let (config, token) = match begin() {
        Ok(begun) => begun,
        Err(fault) => {
            tracing::error!(%fault, "runner.start");
            return ExitCode::FAILURE;
        }
    };
    let Ok(runtime) = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    else {
        return ExitCode::FAILURE;
    };
    runtime.block_on(serve(config, token))
}

pub(super) fn run() -> ExitCode {
    let arguments: Vec<String> = std::env::args().collect();
    if arguments.len() == 2 && arguments[1] == "packages" {
        return if serde_json::to_writer(std::io::stdout().lock(), &install::packages::manifest())
            .is_ok()
        {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    if arguments.len() == 2 && arguments[1] == "ready" {
        let volume = std::env::var_os("ANIMA_RUNNER_DATA")
            .map_or_else(|| PathBuf::from("/var/lib/anima-runner"), PathBuf::from);
        return if health::ready(&volume)
            && packages(&volume).is_some_and(|list| !list.is_empty())
            && health::ready(&volume)
        {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    if arguments.len() == 1 {
        return supervise();
    }
    helper(&arguments).unwrap_or(ExitCode::from(2))
}
