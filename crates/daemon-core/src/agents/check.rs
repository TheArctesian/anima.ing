//! The pure check of a recipe before anything runs (BOT-060 to BOT-064, BOT-066, BOT-070,
//! BOT-078). A recipe that fails never reaches a step.

use std::fmt;

use chrono::NaiveDate;

use super::recipe::{Citation, Command, Fetch, Pin, Recipe, SelfUpdate, SignIn, Step, Terms};
use crate::inventory::{Os, PROBES, ToolName, is_version};

/// Where in a recipe a refusal is: the review screen names the step (BOT-063).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Install(usize),
    Update(usize),
    Status,
    SignIn,
    Recipe,
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Install(at) => write!(f, "install step {}", at + 1),
            Self::Update(at) => write!(f, "update step {}", at + 1),
            Self::Status => f.write_str("the status command"),
            Self::SignIn => f.write_str("the sign-in command"),
            Self::Recipe => f.write_str("the recipe"),
        }
    }
}

/// Why a recipe is refused. Each value is catalog data, never device or person text (LOG-007).
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error("{0} needs root (BOT-063)")]
    Root(Place),
    #[error("{0} takes text that is not a fixed argument (BOT-061)")]
    FreeText(Place),
    #[error("{0} downloads outside a checked fetch (BOT-062)")]
    Download(Place),
    #[error("{0} runs a script that it did not fetch and check (BOT-062)")]
    Unfetched(Place),
    #[error("{0} names an address that is not a plain https address (BOT-062)")]
    Address(Place),
    #[error("{0} pins a version that is not a version (BOT-059)")]
    Version(Place),
    #[error("{0} opens a port (BOT-064)")]
    Port(Place),
    #[error("{0} starts a service or a program at login (BOT-064)")]
    Service(Place),
    #[error("{0} touches a login, a token or a key (BOT-023, BOT-066)")]
    Login(Place),
    #[error("{0} offers the login of a different vendor (BOT-078)")]
    ForeignLogin(Place),
    #[error("{0} has no page of the vendor and date of reading")]
    Citation(Place),
    #[error("the recipe carries the terms row of a different vendor (BOT-041)")]
    Terms,
    #[error("the recipe names no system, or a system out of scope (BOT-077)")]
    Systems,
    #[error("the program has no probe with a home of its own (BOT-070, CAP-025)")]
    Probe,
    #[error("the catalog holds two recipes of {}", .0.as_str())]
    Twice(ToolName),
}

/// Programs that run as root or ask for a password (BOT-063), and package managers of the
/// system that need root (the table of recipes: apt, dnf and apk are not used).
const ROOT: &[&str] = &[
    "sudo", "su", "doas", "pkexec", "run0", "apt", "apt-get", "dnf", "yum", "apk", "pacman",
    "zypper", "snap",
];

/// Programs that run text as a program, or start another program (BOT-061).
const INDIRECT: &[&str] = &[
    "sh",
    "bash",
    "zsh",
    "dash",
    "ksh",
    "fish",
    "env",
    "eval",
    "exec",
    "xargs",
    "nohup",
    "setsid",
    "nice",
    "timeout",
    "osascript",
    "python",
    "python3",
    "perl",
    "ruby",
    "node",
];

const DOWNLOADERS: &[&str] = &["curl", "wget", "fetch", "aria2c"];

const SERVICES: &[&str] = &["systemctl", "launchctl", "loginctl", "service", "crontab"];

/// Programs that read a key store (BOT-023).
const KEY_STORES: &[&str] = &["security", "secret-tool"];

const PORT_FLAGS: &[&str] = &["--port", "--listen", "--bind", "--host"];

/// Words of an argument that touch a login (BOT-023, BOT-066).
const LOGIN_WORDS: &[&str] = &[
    "setup-token",
    "api-key",
    "api_key",
    ".claude",
    ".codex",
    "auth.json",
    "credentials",
    "token",
    "keychain",
    "cookie",
];

/// The longest fixed argument.
const LONGEST_ARGUMENT: usize = 128;

/// Checks one recipe (BOT-060 to BOT-064, BOT-066, BOT-070, BOT-078).
///
/// # Errors
/// The first [`Refusal`] found.
pub fn check(recipe: &Recipe) -> Result<(), Refusal> {
    recipe_rules(recipe)?;
    steps(recipe.install, Place::Install)?;
    steps(recipe.update, Place::Update)?;
    command(&recipe.status, Place::Status)?;
    sign_in(recipe)
}

/// Checks each recipe of `catalog`, and that no program has two (BOT-060).
///
/// # Errors
/// The first [`Refusal`] found.
pub fn check_catalog(catalog: &[Recipe]) -> Result<(), Refusal> {
    for (at, recipe) in catalog.iter().enumerate() {
        check(recipe)?;
        if catalog[..at]
            .iter()
            .any(|before| before.tool == recipe.tool)
        {
            return Err(Refusal::Twice(recipe.tool));
        }
    }
    Ok(())
}

fn recipe_rules(recipe: &Recipe) -> Result<(), Refusal> {
    if recipe.opens_port {
        return Err(Refusal::Port(Place::Recipe));
    }
    if recipe.starts_at_login {
        return Err(Refusal::Service(Place::Recipe));
    }
    if matches!(recipe.terms, Terms::Row(vendor) if vendor != recipe.vendor) {
        return Err(Refusal::Terms);
    }
    let systems = !recipe.systems.is_empty() && !recipe.systems.contains(&Os::Windows);
    if !systems {
        return Err(Refusal::Systems);
    }
    let probe = PROBES.iter().find(|probe| probe.tool == recipe.tool);
    if !probe.is_some_and(|probe| probe.own_home) {
        return Err(Refusal::Probe);
    }
    if recipe.install.is_empty() {
        return Err(Refusal::Unfetched(Place::Install(0)));
    }
    self_update(recipe.self_update)
}

fn self_update(update: SelfUpdate) -> Result<(), Refusal> {
    let SelfUpdate::SwitchedOff(environment) = update else {
        return Ok(());
    };
    let plain = |name: &str| {
        !name.is_empty()
            && name
                .bytes()
                .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_')
    };
    let sound = !environment.is_empty()
        && environment
            .iter()
            .all(|(name, value)| plain(name) && fixed(value));
    if sound {
        Ok(())
    } else {
        Err(Refusal::FreeText(Place::Recipe))
    }
}

fn steps(steps: &[Step], place: fn(usize) -> Place) -> Result<(), Refusal> {
    let mut fetched = false;
    for (at, step) in steps.iter().enumerate() {
        match step {
            Step::Fetch(one) => {
                fetch(one, place(at))?;
                fetched = true;
            }
            Step::RunFetched { arguments, .. } if fetched => arguments_of(arguments, place(at))?,
            Step::RunFetched { .. } => return Err(Refusal::Unfetched(place(at))),
            Step::Run(one) => command(one, place(at))?,
        }
    }
    Ok(())
}

fn fetch(fetch: &Fetch, place: Place) -> Result<(), Refusal> {
    if !plain_address(fetch.address) {
        return Err(Refusal::Address(place));
    }
    if matches!(fetch.version, Pin::Exact(version) if !is_version(version)) {
        return Err(Refusal::Version(place));
    }
    citation(fetch.citation, place)
}

fn command(command: &Command, place: Place) -> Result<(), Refusal> {
    let program = command.program;
    let named = !program.is_empty()
        && program.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"-_.".contains(&byte)
        });
    if !named || INDIRECT.contains(&program) {
        return Err(Refusal::FreeText(place));
    }
    for (list, refusal) in [
        (ROOT, Refusal::Root(place)),
        (DOWNLOADERS, Refusal::Download(place)),
        (SERVICES, Refusal::Service(place)),
        (KEY_STORES, Refusal::Login(place)),
    ] {
        if list.contains(&program) {
            return Err(refusal);
        }
    }
    arguments_of(command.arguments, place)?;
    citation(command.citation, place)
}

fn arguments_of(arguments: &[&str], place: Place) -> Result<(), Refusal> {
    for argument in arguments {
        if !fixed(argument) {
            return Err(Refusal::FreeText(place));
        }
        if ROOT.contains(argument) {
            return Err(Refusal::Root(place));
        }
        if PORT_FLAGS
            .iter()
            .any(|flag| argument.split('=').next() == Some(flag))
        {
            return Err(Refusal::Port(place));
        }
        let lower = argument.to_ascii_lowercase();
        if LOGIN_WORDS.iter().any(|word| lower.contains(word)) {
            return Err(Refusal::Login(place));
        }
    }
    Ok(())
}

fn sign_in(recipe: &Recipe) -> Result<(), Refusal> {
    match recipe.sign_in {
        SignIn::Account { vendor, .. } if vendor != recipe.vendor => {
            Err(Refusal::ForeignLogin(Place::SignIn))
        }
        SignIn::Account { command: one, .. } => command(&one, Place::SignIn),
        SignIn::Key { how } if how.trim().is_empty() => Err(Refusal::FreeText(Place::SignIn)),
        SignIn::Key { .. } => Ok(()),
    }
}

/// A fixed argument: printable ASCII with no character that a shell or a template reads.
fn fixed(argument: &str) -> bool {
    (1..=LONGEST_ARGUMENT).contains(&argument.len())
        && argument
            .bytes()
            .all(|byte| byte.is_ascii_graphic() && !b"$`;|&<>(){}[]*?!~'\"\\#%".contains(&byte))
}

/// An `https` address with a host, no user name, no space and no control character.
fn plain_address(address: &str) -> bool {
    let Some(rest) = address.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    address.len() <= 2048
        && !host.is_empty()
        && !host.contains('@')
        && address.bytes().all(|byte| byte.is_ascii_graphic())
}

fn citation(citation: Citation, place: Place) -> Result<(), Refusal> {
    let dated = NaiveDate::parse_from_str(citation.read_on, "%Y-%m-%d").is_ok();
    if dated && plain_address(citation.page) {
        Ok(())
    } else {
        Err(Refusal::Citation(place))
    }
}
