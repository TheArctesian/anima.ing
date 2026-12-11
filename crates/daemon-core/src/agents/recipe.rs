//! The shape of a recipe of the catalog (BOT-040, BOT-059 to BOT-064, BOT-067, BOT-071, BOT-074).
//! Every value is compiled into the daemon (BOT-060); nothing here comes from the hub, the operator
//! or an AI agent at run time (BOT-061).

use crate::inventory::{Os, ToolName};

/// The vendor that publishes an agent program, and whose terms row applies (BOT-038).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Vendor {
    Anthropic,
    OpenAi,
}

/// The row of the vendor terms table of BOT-038 that the review screen shows (BOT-041).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Terms {
    Row(Vendor),
    NotChecked,
}

/// Where a command of a recipe was read, and on which day (`BI2a`: a source address and a date
/// for each command). `verified` is false for a command that the table of recipes marks "not
/// verified": a person checks it in `BI11` before it runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Citation {
    /// The `https` page of the vendor.
    pub page: &'static str,
    /// `YYYY-MM-DD`.
    pub read_on: &'static str,
    pub verified: bool,
}

/// One program with its fixed arguments (BOT-061). The program is a bare name that the daemon
/// finds in the path, never a line of text for a shell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Command {
    pub program: &'static str,
    pub arguments: &'static [&'static str],
    pub citation: Citation,
}

/// What the daemon checks a downloaded script against before it runs it (BOT-059, BOT-062).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Checksum {
    Sha256([u8; 32]),
    /// The review screen says "the vendor gives none"; the daemon writes the SHA-256 that it
    /// found to the audit log before the run (BOT-062).
    VendorGivesNone,
}

/// The version that a step installs (BOT-059).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pin {
    Exact(&'static str),
    /// Whatever version the vendor serves on the day of the install.
    VendorCurrent,
}

/// A script of the vendor: downloaded to a file, checked, and only then run (BOT-062).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fetch {
    /// The final `https` address of the script: a redirect is refused (K12 Section 6).
    pub address: &'static str,
    pub checksum: Checksum,
    pub version: Pin,
    pub citation: Citation,
}

/// The shell that runs a fetched script file. Never `-c` with text (BOT-061).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shell {
    Sh,
    Bash,
}

impl Shell {
    #[must_use]
    pub const fn program(self) -> &'static str {
        match self {
            Self::Sh => "sh",
            Self::Bash => "bash",
        }
    }
}

/// One fixed step of an install or an update (BOT-061).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Fetch(Fetch),
    /// Runs the file of the `Fetch` before it, with fixed arguments.
    RunFetched {
        shell: Shell,
        arguments: &'static [&'static str],
    },
    Run(Command),
}

/// How the program changes its own version (BOT-071).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelfUpdate {
    /// The vendor's page says nothing about it.
    NotStated,
    /// The program updates itself and no switch against it is verified: the hub logs a new
    /// version as "changed by the vendor".
    On,
    /// The fixed environment of each run that turns the self-update off.
    SwitchedOff(&'static [(&'static str, &'static str)]),
}

/// The sign-in kind of BOT-067. Anima.ing never takes, shows or keeps a key or a token (BOT-066).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignIn {
    /// Kind (a): the account login of `vendor`, in its own flow on the machine.
    Account { vendor: Vendor, command: Command },
    /// Kind (b): a key that the operator sets in the program on the machine; `how` is the text of
    /// the review screen (BOT-078).
    Key { how: &'static str },
}

/// One recipe of the catalog: one agent program, its fixed steps and what the review screen shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recipe {
    /// The program, and the probe of BOT-022 that checks it after the install (BOT-070).
    pub tool: ToolName,
    pub vendor: Vendor,
    pub terms: Terms,
    pub systems: &'static [Os],
    pub install: &'static [Step],
    pub update: &'static [Step],
    pub self_update: SelfUpdate,
    /// The status command of BOT-022, read for its exit code and method name only.
    pub status: Command,
    pub sign_in: SignIn,
    /// BOT-064: no recipe of the first version opens a port.
    pub opens_port: bool,
    /// BOT-059, BOT-064: no recipe of the first version starts at login or as a service.
    pub starts_at_login: bool,
    pub machines: Machines,
    pub offer: Offer,
}

/// The machines that a recipe may run on (BOT-076).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Machines {
    Any,
    /// Only a machine that the operator owns.
    OwnedByOperator,
}

/// Whether a release offers a recipe: a release can switch one off (BOT-074).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    On,
    SwitchedOff,
}

impl Recipe {
    /// Each citation of each command, in the order of the recipe.
    pub fn citations(&self) -> impl Iterator<Item = Citation> + '_ {
        let steps = self
            .install
            .iter()
            .chain(self.update)
            .filter_map(|step| match step {
                Step::Fetch(fetch) => Some(fetch.citation),
                Step::Run(command) => Some(command.citation),
                Step::RunFetched { .. } => None,
            });
        let sign_in = match self.sign_in {
            SignIn::Account { command, .. } => Some(command.citation),
            SignIn::Key { .. } => None,
        };
        steps.chain([self.status.citation]).chain(sign_in)
    }

    /// Each command is verified, and each script is pinned by version and SHA-256. Only such a
    /// recipe can fill the catalogue of the runner of the hub (K12 Section 6, TH193).
    #[must_use]
    pub fn verified(&self) -> bool {
        let pinned = self
            .install
            .iter()
            .chain(self.update)
            .all(|step| match step {
                Step::Fetch(fetch) => {
                    matches!(fetch.checksum, Checksum::Sha256(_))
                        && matches!(fetch.version, Pin::Exact(_))
                }
                Step::RunFetched { .. } | Step::Run(_) => true,
            });
        pinned && self.citations().all(|citation| citation.verified)
    }
}
