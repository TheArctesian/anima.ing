//! Personal daemon enrollment and initial workspace policy.
use super::{CodeSource, ExitCode, Home, KeyStore, TokenStore, cli, failure, read_code, usage};
#[cfg(unix)]
use super::{serves_a_person, start_here};
use anima_daemon::hub::{HubClient, TIMEOUT, enrolment::Enrolment};

pub(super) async fn enrol(
    code: CodeSource,
    hub: anima_daemon::config::origin::Origin,
    home: &Home,
    remote_code: bool,
) -> ExitCode {
    let code = match code {
        CodeSource::Given(code) => {
            eprintln!("{}", cli::ARGV_WARNING);
            code
        }
        CodeSource::Stdin => match read_code() {
            Ok(code) => code,
            Err(error) => return usage(&error),
        },
    };
    let client = match HubClient::reaching(hub.reach(), &home.link_socket(), TIMEOUT) {
        Ok(client) => client,
        Err(error) => return failure(&error),
    };
    let store = TokenStore::open(home);
    let enrolment = Enrolment {
        hub: &client,
        origin: hub,
        home,
        store: &store,
        now: chrono::Utc::now(),
    };
    let fresh = match home.read_config() {
        Ok(current) => current.is_none(),
        Err(error) => return failure(&error),
    };
    #[cfg(unix)]
    if !remote_code
        && serves_a_person(home.dir())
        && let Err(error) = start_here::turn_and_say(home, false)
    {
        return failure(&error);
    }
    match enrolment.spend(code).await {
        Ok(name) => {
            // A new enrolment is a new identity: no key of an earlier one stays (R-147).
            if let Err(error) = KeyStore::open(home).forget() {
                return failure(&error);
            }
            #[cfg(unix)]
            if remote_code
                && fresh
                && serves_a_person(home.dir())
                && let Some(user) = std::env::var_os("HOME")
            {
                setup_workspace(home, std::path::Path::new(&user));
            }
            #[cfg(not(unix))]
            let _ = (fresh, remote_code);
            eprintln!("Enrolled {name}. Start the daemon with `anima-daemon run`.");
            ExitCode::SUCCESS
        }
        Err(error) => failure(&error),
    }
}

#[cfg(unix)]
fn setup_workspace(home: &Home, user: &std::path::Path) {
    match start_here::first_workspace(home, user) {
        Ok(true) => eprintln!(
            "Supervised remote Code and conversation sharing are enabled in ~/Anima-Workspaces. Turn off starts with anima-daemon threads here off."
        ),
        Ok(false) => eprintln!("Kept the existing Code settings or folder."),
        Err(error) => eprintln!("Could not set up the Code workspace: {error}"),
    }
}
