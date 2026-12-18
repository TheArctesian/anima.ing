//! The account of a program that no thread of the runner reported (DEF-019, THR-132): the runner
//! starts the program by itself, as it does for the models (TH104), asks it only for its account
//! and its limits, and ends it. `codex app-server` answers `account/read` and
//! `account/rateLimits/read` with no thread; Claude Code names its account in its answer to
//! `initialize` (R-785) and gives its limits in its answer to `get_usage`, with no turn, as T3
//! Code asks it (AU-19).
//!
//! Each account profile of a program is asked with its folder in the variable of the program
//! (R-784), so that it gives its own account.
//!
//! The answer goes only into the memory of the runner, as the report of a thread does (THR-051).
//! No line of the program and no fact of the account goes to a log (LOG-007).

use std::path::PathBuf;

use agent_threads::control::{MAX_PROFILES, Outcome};
use agent_threads::drive::{
    AccountFacts, ClaudeInput, CodexInput, Program, claude_account, claude_usage, codex_account,
    codex_limits,
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::Value;
use tokio::sync::mpsc;

use super::super::login::asking::{self, Fault, Heard};
use super::super::{Runner, login, models};
use super::profiles;

/// The programs whose account the runner asks for by itself: each with its usual folder and
/// each of its account profiles (R-784).
const ASKED: [Program; 2] = profiles::PROGRAMS;
/// The most asks at one time: the usual folder of each program and each named profile.
const MOST_ASKS: usize = ASKED.len() + MAX_PROFILES;
/// A report or an ask younger than this is not asked again. The daemon reads the accounts each
/// 15 minutes, so each of its reads finds the answer of an ask that its earlier read started.
const FRESH: TimeDelta = TimeDelta::minutes(10);
/// The ID of the `initialize` of Claude Code.
const CLAUDE_CALL: &str = "account";
/// The ID of the `get_usage` of Claude Code, after its `initialize`.
const CLAUDE_USAGE_CALL: &str = "usage";
/// The IDs of the two calls of Codex after `initialize` (ID 1).
const ACCOUNT_CALL: i64 = 2;
const LIMITS_CALL: i64 = 3;

/// A program with the handle of its account profile: `None` for its usual folder.
pub type Asked = (Program, Option<String>);
/// The end of one ask: the facts of the account, `None` when the program gave none.
pub type Answered = (Asked, Result<Option<AccountFacts>, Fault>);

/// The asks of accounts that run, and when each program and profile was last asked.
pub struct Asks {
    pub sender: mpsc::Sender<Answered>,
    pub receiver: Option<mpsc::Receiver<Answered>>,
    open: Vec<Asked>,
    started: Vec<(Asked, DateTime<Utc>)>,
}

impl Default for Asks {
    fn default() -> Self {
        let (sender, receiver) = mpsc::channel(MOST_ASKS);
        Self {
            sender,
            receiver: Some(receiver),
            open: Vec::new(),
            started: Vec::new(),
        }
    }
}

impl Asks {
    /// Whether the account of `asked`, last reported at `reported`, is asked at `now`: no ask of
    /// it runs, and neither the report nor the last ask is younger than [`FRESH`].
    fn due(&self, asked: &Asked, reported: Option<DateTime<Utc>>, now: DateTime<Utc>) -> bool {
        let started = self
            .started
            .iter()
            .find(|(of, _)| of == asked)
            .map(|(_, at)| *at);
        !self.open.contains(asked)
            && [reported, started]
                .into_iter()
                .flatten()
                .all(|at| now - at >= FRESH)
    }

    fn start(&mut self, asked: &Asked, now: DateTime<Utc>) {
        self.open.push(asked.clone());
        self.started.retain(|(of, _)| of != asked);
        self.started.push((asked.clone(), now));
    }
}

impl Runner {
    /// The call `accounts`: the accounts known now. A call of the person also starts an ask of
    /// each program and profile whose account is not fresh, for the next call; a process of an
    /// agent starts no program (R-315).
    pub(in super::super) fn accounts_call(
        &mut self,
        of_the_person: bool,
        now: DateTime<Utc>,
    ) -> Outcome {
        let accounts = self.said.accounts.rows();
        let profiles = self.profiles.clone();
        let wanted = profiles
            .rows()
            .into_iter()
            .filter(|_| of_the_person)
            .filter(|row| ASKED.contains(&row.program));
        for profile in wanted {
            let named = profile.folder.is_some().then(|| profile.handle.clone());
            let asked = (profile.program, named);
            let reported = accounts
                .iter()
                .find(|row| row.program == asked.0 && row.profile == asked.1)
                .map(|row| row.at);
            if !self.account_asks.due(&asked, reported, now) {
                continue;
            }
            let program = asked.0;
            let Some(path) = login::find(program, &self.env, login::executable, login::trusted)
            else {
                continue;
            };
            self.account_asks.start(&asked, now);
            let env = models::environment(program, self.env.clone(), &path);
            let env = profiles::bound(env, profile.folder.is_some().then_some(&profile));
            let sender = self.account_asks.sender.clone();
            tokio::spawn(async move {
                let facts = ask(program, path, env).await;
                if let Err(fault) = facts {
                    let why = fault.words();
                    tracing::info!(?program, why, "a program did not give its account");
                }
                // A runner that ended does not need the answer.
                let _ = sender.send((asked, facts)).await;
            });
        }
        Outcome::Accounts { accounts }
    }

    /// The end of one ask: its facts are kept as a report of the program and profile at `now`.
    pub(in super::super) fn account_asked(&mut self, answered: Answered, now: DateTime<Utc>) {
        let (asked, facts) = answered;
        self.account_asks.open.retain(|open| *open != asked);
        if let Ok(Some(facts)) = facts {
            let (program, profile) = asked;
            self.said
                .accounts
                .note((program, profile.as_deref()), facts, now);
        }
    }
}

/// Asks `program` for its account and its limits.
async fn ask(
    program: Program,
    path: PathBuf,
    env: Vec<(String, String)>,
) -> Result<Option<AccountFacts>, Fault> {
    let asked = asking::Asked { program, path, env };
    if program == Program::ClaudeCode {
        let mut account = None;
        return asking::ask(asked, ClaudeInput::initialize(CLAUDE_CALL), |value| {
            claude_heard(&mut account, value)
        })
        .await;
    }
    let mut gathered = Gathered::default();
    asking::ask(asked, CodexInput::initialize(1), |value| {
        gathered.heard(value)
    })
    .await
}

/// One line of Claude Code: after its answer to `initialize`, kept in `account`, the call
/// `get_usage`; its answer ends the ask. An error answer to `get_usage`, from a version that does
/// not know it, gives the account with no limits.
fn claude_heard(account: &mut Option<AccountFacts>, value: &Value) -> Heard<Option<AccountFacts>> {
    let response = &value["response"];
    if value["type"] != "control_response" {
        return Heard::Nothing;
    }
    if response["request_id"] == CLAUDE_CALL {
        *account = claude_account(&response["response"]["account"]);
        return Heard::Write(vec![ClaudeInput::usage(CLAUDE_USAGE_CALL)]);
    }
    if response["request_id"] != CLAUDE_USAGE_CALL {
        return Heard::Nothing;
    }
    let limits = (response["subtype"] == "success")
        .then(|| claude_usage(&response["response"]))
        .flatten();
    Heard::Done(joined(account.take(), limits))
}

/// The answer to one of the two calls.
enum Answer {
    Waiting,
    /// The facts of the answer; `None` for an answer with no facts, or an error.
    Given(Option<AccountFacts>),
}

/// What the answers to the two calls gave so far.
struct Gathered {
    account: Answer,
    limits: Answer,
}

impl Default for Gathered {
    fn default() -> Self {
        Self {
            account: Answer::Waiting,
            limits: Answer::Waiting,
        }
    }
}

impl Gathered {
    /// One line of Codex: after `initialize` the two calls, after both answers the facts.
    fn heard(&mut self, value: &Value) -> Heard<Option<AccountFacts>> {
        if asking::initialized(value) {
            return Heard::Write(vec![
                CodexInput::initialized(),
                CodexInput::account_read(ACCOUNT_CALL),
                CodexInput::account_limits_read(LIMITS_CALL),
            ]);
        }
        if value.get("method").is_some() {
            return Heard::Nothing;
        }
        // An error has no `result`: it says nothing of the account, not that it signed out.
        let result = value.get("result");
        match value["id"].as_i64() {
            Some(ACCOUNT_CALL) => self.account = Answer::Given(result.and_then(codex_account)),
            Some(LIMITS_CALL) => {
                let limits = result.and_then(|result| codex_limits(&result["rateLimits"]));
                self.limits = Answer::Given(limits);
            }
            _ => return Heard::Nothing,
        }
        match (&mut self.account, &mut self.limits) {
            (Answer::Given(account), Answer::Given(limits)) => {
                Heard::Done(joined(account.take(), limits.take()))
            }
            _ => Heard::Nothing,
        }
    }
}

/// The account with its limits; a program that signed out has no limits.
fn joined(account: Option<AccountFacts>, limits: Option<AccountFacts>) -> Option<AccountFacts> {
    match (account, limits) {
        (Some(account), _) if account.signed_out => Some(account),
        (Some(mut account), Some(limits)) => {
            account.merge(limits);
            Some(account)
        }
        (account, limits) => account.or(limits),
    }
}

#[cfg(test)]
mod tests;
