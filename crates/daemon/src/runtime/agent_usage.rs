//! Counts the session files of the AI agent programs for the pusher (AIS-018, AIS-019,
//! AIS-022, AIS-024, THR-149).

#[cfg(unix)]
mod grok;
#[cfg(all(unix, test))]
mod grok_tests;
#[cfg(unix)]
pub(super) mod runner;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use daemon_core::agent_usage::UsageState;
use tokio::sync::mpsc;
use tokio::time::{MissedTickBehavior, interval};

use crate::config::agent_usage::UsageSettings;
use crate::config::home::Home;
use crate::push::Event;
use crate::readers::Platform;
use crate::readers::agent_sessions::{AgentSessions, user_home};
use crate::report;
use crate::sampling::agent_usage::{ProgramAccount, UsageReport, UsageWatch};

/// K8 Section 4.
const COUNT_EVERY: Duration = Duration::from_mins(15);

/// AIS-024.
pub(super) enum Counting {
    Reading(Box<AgentSessions>),
    Silent(UsageState),
}

/// The configuration folder of Grok that names its sessions folder (AU-20).
const GROK_HOME: &str = "GROK_HOME";

/// Settings that cannot be read turn the function off (AIS-008, AIS-024).
pub(super) fn counting(home: &Home, env: impl Fn(&str) -> Option<String>) -> Counting {
    let Some(user) = user_home(&env) else {
        return Counting::Silent(UsageState::SystemUnit);
    };
    // Grok reads a relative `GROK_HOME` from its own working folder, which the daemon does not know.
    let grok = env(GROK_HOME)
        .map(PathBuf::from)
        .filter(|folder| folder.is_absolute());
    match UsageSettings::read(home) {
        Ok(settings) if !settings.off => {
            let macos = Platform::current() == Platform::Macos;
            let mut sessions = AgentSessions::new(user, macos, settings);
            if let Some(grok) = grok {
                sessions = sessions.with_grok_home(grok);
            }
            // The runner of this daemon keeps the account profiles in its record (AU-18).
            #[cfg(unix)]
            let sessions = sessions.with_profiles_of(crate::threads::link::folder(home.dir()));
            Counting::Reading(Box::new(sessions))
        }
        Ok(_) => Counting::Silent(UsageState::TurnedOff),
        Err(error) => {
            report::agent_usage_settings_refused(&error);
            Counting::Silent(UsageState::TurnedOff)
        }
    }
}

/// AIS-019.
pub(super) async fn count(
    counting: Counting,
    events: mpsc::Sender<Event>,
    stopping: Arc<AtomicBool>,
) {
    let mut sessions = match counting {
        Counting::Reading(sessions) => *sessions,
        Counting::Silent(state) => {
            report::agent_usage(state);
            let silent = UsageReport {
                state,
                session_days: Vec::new(),
                accounts: None,
            };
            events.send(Event::AgentUsage(silent)).await.ok();
            return;
        }
    };
    report::agent_usage(UsageState::Reading);
    let mut watch = UsageWatch::new();
    #[cfg(unix)]
    let grok_client = grok::client_builder().build().ok();
    let mut heard = Heard::default();
    let mut ticks = interval(COUNT_EVERY);
    ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        ticks.tick().await;
        let stop = Arc::clone(&stopping);
        let read = tokio::task::spawn_blocking(move || {
            let read = sessions.scan(&stop);
            (sessions, read)
        });
        let Ok((back, read)) = read.await else {
            report::agent_usage_read_failed();
            return;
        };
        sessions = back;
        #[cfg(unix)]
        // Turned off, the daemon reports no account and asks Grok nothing, so the hub deletes
        // what it had (THR-149).
        let accounts = if sessions.sends_accounts() {
            let runner = runner::accounts(|name| std::env::var(name).ok()).await;
            let grok = match &grok_client {
                Some(client) => {
                    grok::account(client, sessions.grok_home(), chrono::Utc::now()).await
                }
                None => None,
            };
            heard.joined(runner, grok)
        } else {
            Some(Vec::new())
        };
        #[cfg(not(unix))]
        let accounts = heard.joined(None, None);
        let report = UsageReport {
            state: UsageState::Reading,
            session_days: watch.changed(read),
            accounts,
        };
        if events.send(Event::AgentUsage(report)).await.is_err() {
            return;
        }
    }
}

/// The last accounts of the runner (THR-132), so that a read in which the runner does not answer
/// still sends them beside the Grok account (AU-21): a present list is the whole set, and the hub
/// deletes each account that it does not name (K8 Section 4).
#[derive(Default)]
struct Heard {
    runner: Option<Vec<ProgramAccount>>,
    /// The last read gave a Grok account, so a read with none must send the list once, for the
    /// hub to delete it.
    grok: bool,
}

impl Heard {
    /// The accounts of this read; `None`, which keeps what the hub has, when neither the runner
    /// nor Grok gave one and no Grok account went away, and while the runner has not answered once
    /// since the start: a list with only Grok would delete the accounts of the runner at the hub.
    fn joined(
        &mut self,
        runner: Option<Vec<ProgramAccount>>,
        grok: Option<ProgramAccount>,
    ) -> Option<Vec<ProgramAccount>> {
        let grok_gone = std::mem::replace(&mut self.grok, grok.is_some()) && grok.is_none();
        if runner.is_some() {
            self.runner = runner;
        } else if self.runner.is_none() || (grok.is_none() && !grok_gone) {
            return None;
        }
        let mut accounts = self.runner.clone().unwrap_or_default();
        accounts.extend(grok);
        Some(accounts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::agent_usage::SETTINGS_FILE;

    fn decided(settings: Option<&str>, daemon_home: Option<&str>) -> Counting {
        let dir = tempfile::tempdir().expect("a folder");
        let home = Home::at(dir.path().to_owned());
        if let Some(text) = settings {
            std::fs::write(dir.path().join(SETTINGS_FILE), text).expect("written");
        }
        let env = |name: &str| match name {
            "HOME" => Some("/home/me".to_owned()),
            "USERPROFILE" => Some("C:/Users/me".to_owned()),
            "ANIMA_DAEMON_HOME" => daemon_home.map(str::to_owned),
            _ => None,
        };
        counting(&home, env)
    }

    fn program(source: daemon_core::agent_usage::Source) -> ProgramAccount {
        ProgramAccount {
            source,
            facts: agent_threads::drive::AccountFacts::default(),
            profile: None,
        }
    }

    #[test]
    fn au_21_the_grok_account_goes_with_the_last_accounts_of_the_runner() {
        use daemon_core::agent_usage::Source;

        let mut heard = Heard::default();
        assert_eq!(heard.joined(None, None), None, "nothing new");
        let grok = || Some(program(Source::Grok));
        assert_eq!(
            heard.joined(None, grok()),
            None,
            "no runner has answered since the start: the hub keeps the accounts of the runner"
        );
        let runner = Some(vec![program(Source::Codex)]);
        assert_eq!(
            heard.joined(runner, grok()),
            Some(vec![program(Source::Codex), program(Source::Grok)])
        );
        assert_eq!(
            heard.joined(None, grok()),
            Some(vec![program(Source::Codex), program(Source::Grok)]),
            "a runner that did not answer keeps its accounts at the hub"
        );
        assert_eq!(
            heard.joined(None, None),
            Some(vec![program(Source::Codex)]),
            "signed out of Grok: the hub deletes its account"
        );
        assert_eq!(heard.joined(None, None), None, "once");
        assert_eq!(
            heard.joined(Some(Vec::new()), None),
            Some(Vec::new()),
            "signed out everywhere"
        );
    }

    #[test]
    fn ais_024_the_system_unit_does_not_read_sessions() {
        let system = decided(None, Some("/var/lib/anima-daemon"));
        assert!(matches!(system, Counting::Silent(UsageState::SystemUnit)));
    }

    #[test]
    fn ais_008_settings_that_are_off_or_unreadable_turn_the_counts_off() {
        let off = decided(Some(r#"{"off":true}"#), None);
        assert!(matches!(off, Counting::Silent(UsageState::TurnedOff)));
        let misspelt = decided(Some(r#"{"excludeFolders":["/x"]}"#), None);
        assert!(matches!(misspelt, Counting::Silent(UsageState::TurnedOff)));
        assert!(matches!(decided(None, None), Counting::Reading(_)));
        let excluded = decided(
            Some(if cfg!(windows) {
                r#"{"excludedFolders":["C:/x"]}"#
            } else {
                r#"{"excludedFolders":["/x"]}"#
            }),
            None,
        );
        assert!(matches!(excluded, Counting::Reading(_)));
    }

    #[test]
    fn thr_149_a_default_daemon_sends_accounts() {
        let sends = |settings| match decided(settings, None) {
            Counting::Reading(sessions) => sessions.sends_accounts(),
            Counting::Silent(_) => panic!("reading"),
        };
        assert!(sends(None), "no settings file");
        assert!(sends(Some("{}")), "an empty settings file");
        assert!(sends(Some(r#"{"sendAccounts":true}"#)), "turned on");
        assert!(!sends(Some(r#"{"sendAccounts":false}"#)), "turned off");
        let null = decided(Some(r#"{"sendAccounts":null}"#), None);
        assert!(
            matches!(null, Counting::Silent(UsageState::TurnedOff)),
            "null is refused, so the function turns off"
        );
    }
}
