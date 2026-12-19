//! Which installation of the daemon this machine has, from the text of its daemon unit and of its
//! drop-in files (ROL-044). Pure: the caller reads the files. Each unit text is hostile in the
//! sense that a person may have changed it by hand; a form that this cannot read plainly is
//! refused, never guessed.

use std::path::{Path, PathBuf};

use super::layout::{ACCOUNT, Paths};

/// What a unit file, or a drop-in file, sets for the daemon in its `[Service]` section.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnitFacts {
    /// The value of each `ExecStart=` in order; an empty value resets the list (systemd).
    pub exec: Option<Vec<String>>,
    /// An empty `ExecStart=` came: in a drop-in file, the list of the unit before is dropped.
    pub exec_reset: bool,
    pub user: Option<String>,
    /// `ANIMA_DAEMON_HOME` of an `Environment=` line; `Some("")` for a line that does not read, or
    /// for an `EnvironmentFile=`, which may set it; `None` again after a reset of it.
    pub home: Option<String>,
    /// The first directive of this text that would change the new unit too if a drop-in file
    /// held it: the account, the command, or the environment of the daemon.
    pub reaches_new_unit: Option<&'static str>,
    /// The first such directive of a drop-in file that [`UnitFacts::with`] took.
    pub drop_in: Option<&'static str>,
}

/// The directives that a drop-in file must not hold (S5 of the U28 review): a drop-in file stays
/// when the unit is replaced, so it changes the new unit as it changed the legacy one.
const REACH_NEW_UNIT: [&str; 7] = [
    "ExecStart",
    "User",
    "Group",
    "DynamicUser",
    "Environment",
    "UnsetEnvironment",
    "EnvironmentFile",
];

/// The installation that the bootstrap found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// A system unit of the daemon that runs `program`, from before the update function.
    Legacy {
        program: PathBuf,
    },
    /// The layout of the second unit, with both update units: nothing to do.
    Bootstrapped,
    /// The program is in the place of the second unit, but an update unit is missing.
    Partial,
    Refused(Refusal),
}

/// Why the bootstrap leaves this machine as it is. Each names a fact, never a value of a file.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error("no system unit of the daemon ({0}): install it with `anima-daemon install --system`")]
    NoDaemon(PathBuf),
    #[error(
        "the daemon runs as a user unit ({0}); the second unit is for a system unit only, so this machine stays \"Needs a manual installation\""
    )]
    UserUnit(PathBuf),
    #[error("systemd loads the daemon unit from {0}, not from the folder of the system units")]
    Elsewhere(PathBuf),
    #[error(
        "a program is already at {0}, but the daemon unit does not start it: remove it, then run the bootstrap again"
    )]
    Occupied(PathBuf),
    #[error("the ExecStart= of the daemon unit is not one plain `<program> run`")]
    ExecStart,
    #[error("the daemon unit does not run as the account {ACCOUNT}")]
    Account,
    #[error("the daemon unit does not set ANIMA_DAEMON_HOME to {0}")]
    Home(PathBuf),
    #[error(
        "the program is at {0}, but an update unit is missing: run the bootstrap of a release again"
    )]
    Partial(PathBuf),
    #[error(
        "{0} is not a folder of root that only root can write: correct its owner or its mode, then run the bootstrap again"
    )]
    ProgramFolder(PathBuf),
    #[error(
        "{0} is not a folder of root that only root can read and write: correct its owner or its mode, then run the bootstrap again"
    )]
    OwnFolder(PathBuf),
    #[error(
        "the drop-in file {file} sets {directive}=, which would change the new daemon unit too: move that line out of it, then run the bootstrap again"
    )]
    DropIn {
        file: PathBuf,
        directive: &'static str,
    },
    #[error(
        "the daemon unit or a drop-in file changed on the disk since systemd loaded it, so systemd would apply a file that the bootstrap did not read: run `systemctl daemon-reload`, look at `systemctl cat anima-daemon.service` again, then run the bootstrap again"
    )]
    ChangedOnDisk,
    #[error(
        "{0} is not a plain file of root that only root can write, in a folder of root that only root can write: correct its owner or its mode, then run the bootstrap again"
    )]
    UnitFile(PathBuf),
}

/// The facts of one unit text, read in lines as systemd reads them ([`logical_lines`]).
#[must_use]
pub fn read_unit(text: &str) -> UnitFacts {
    let mut facts = UnitFacts::default();
    let mut in_service = false;
    for line in logical_lines(text) {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') {
            in_service = line == "[Service]";
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if in_service {
            facts.take(key.trim(), value.trim());
        }
    }
    facts
}

impl UnitFacts {
    fn take(&mut self, key: &str, value: &str) {
        let reaching = REACH_NEW_UNIT.iter().find(|name| **name == key);
        // `Environment=` with a value is the line of the home; only its reset reaches the new unit.
        if key != "Environment" || value.is_empty() {
            self.reaches_new_unit = self.reaches_new_unit.or(reaching.copied());
        }
        match key {
            "ExecStart" if value.is_empty() => {
                self.exec = Some(Vec::new());
                self.exec_reset = true;
            }
            "ExecStart" => self
                .exec
                .get_or_insert_with(Vec::new)
                .push(value.to_owned()),
            "User" => self.user = Some(value.to_owned()),
            // An empty assignment resets the list of variables (systemd).
            "Environment" if value.is_empty() => self.home = None,
            "Environment" => {
                if let Some(home) = environment_home(value) {
                    self.home = Some(home);
                }
            }
            "UnsetEnvironment" if value.contains("ANIMA_DAEMON_HOME") => self.home = None,
            "EnvironmentFile" => self.home = Some(String::new()),
            _ => {}
        }
    }

    /// These facts with those of a drop-in file read after them (systemd: a later file wins).
    #[must_use]
    pub fn with(mut self, drop_in: Self) -> Self {
        if let Some(exec) = drop_in.exec {
            let mut all = if drop_in.exec_reset {
                Vec::new()
            } else {
                self.exec.take().unwrap_or_default()
            };
            all.extend(exec);
            self.exec = Some(all);
        }
        self.user = drop_in.user.or(self.user);
        self.home = drop_in.home.or(self.home);
        self.drop_in = self.drop_in.or(drop_in.reaches_new_unit);
        self
    }
}

/// The blanks that systemd skips before a comment mark (`WHITESPACE` of systemd).
const BLANKS: [char; 4] = [' ', '\t', '\n', '\r'];

/// The lines of a unit text as systemd joins them (`config_parse`; U11 final pass, B4). A comment
/// line (`#` or `;` first after blanks) is dropped, also inside a continued line; a line continues
/// on the next only when it ends with an odd number of backslashes, and the last one becomes a
/// space. So `X=a \\` ends its line, and a comment never hides the line after it. The first byte
/// order mark at the start of a line is dropped, after the test for a comment.
fn logical_lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut open = String::new();
    let mut mark_seen = false;
    for raw in physical_lines(text) {
        if raw.trim_start_matches(BLANKS).starts_with(['#', ';']) {
            continue;
        }
        let raw = match raw.strip_prefix('\u{feff}') {
            Some(rest) if !mark_seen => {
                mark_seen = true;
                rest
            }
            _ => raw,
        };
        let backslashes = raw.len() - raw.trim_end_matches('\\').len();
        if backslashes % 2 == 1 {
            open.push_str(&raw[..raw.len() - 1]);
            open.push(' ');
        } else {
            open.push_str(raw);
            lines.push(std::mem::take(&mut open));
        }
    }
    if !open.is_empty() {
        lines.push(open);
    }
    lines
}

/// The lines of `text` as systemd reads them (`read_line`): `\n`, `\r` and `\0` each end a line,
/// and one run of them is one end while no kind repeats in it (`\r\n` is one end); after a `\0`
/// the line has ended.
fn physical_lines(text: &str) -> Vec<&str> {
    const ENDS: [char; 3] = ['\n', '\r', '\0'];
    let mut lines = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let end = rest.find(ENDS).unwrap_or(rest.len());
        lines.push(&rest[..end]);
        let mut seen: Vec<char> = Vec::new();
        let run = rest[end..]
            .chars()
            .take_while(|c| {
                let more = ENDS.contains(c) && !seen.contains(c) && !seen.contains(&'\0');
                seen.push(*c);
                more
            })
            .count();
        rest = &rest[end + run..];
    }
    lines
}

/// The words of a value, with `"` and `'` quotes; `None` for a backslash or an open quote, which
/// systemd reads in ways that this does not follow.
#[must_use]
pub fn words(value: &str) -> Option<Vec<String>> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut quote: Option<char> = None;
    for character in value.chars() {
        match (quote, character) {
            (_, '\\') => return None,
            (None, '"' | '\'') => {
                quote = Some(character);
                word.get_or_insert_with(String::new);
            }
            (Some(open), _) if open == character => quote = None,
            (None, _) if character.is_whitespace() => words.extend(word.take()),
            _ => word.get_or_insert_with(String::new).push(character),
        }
    }
    if quote.is_some() {
        return None;
    }
    words.extend(word);
    Some(words)
}

fn environment_home(value: &str) -> Option<String> {
    let Some(assignments) = words(value) else {
        return value.contains("ANIMA_DAEMON_HOME").then(String::new);
    };
    assignments
        .iter()
        .filter_map(|assignment| assignment.strip_prefix("ANIMA_DAEMON_HOME="))
        .next_back()
        .map(str::to_owned)
}

/// The program of a daemon unit whose only command is `<absolute program> run`.
fn program_of(exec: Option<&[String]>) -> Option<PathBuf> {
    let [command] = exec? else {
        return None;
    };
    let words = words(command)?;
    let [program, run] = words.as_slice() else {
        return None;
    };
    let path = Path::new(program);
    (run == "run" && path.is_absolute() && !program.contains("..")).then(|| path.to_owned())
}

/// The installation of a machine whose daemon unit (with its drop-ins) reads as `unit`.
/// `update_units` tells whether both units of the update are installed, and `user_units` lists
/// the user units of the daemon that the bootstrap found.
#[must_use]
pub fn classify(
    unit: Option<&UnitFacts>,
    paths: &Paths,
    update_units: bool,
    user_units: &[PathBuf],
) -> Found {
    let Some(unit) = unit else {
        return Found::Refused(user_units.first().map_or_else(
            || Refusal::NoDaemon(paths.unit(super::layout::DAEMON_UNIT)),
            |user| Refusal::UserUnit(user.clone()),
        ));
    };
    if let Some(directive) = unit.drop_in {
        return Found::Refused(Refusal::DropIn {
            file: paths.drop_ins(),
            directive,
        });
    }
    let Some(program) = program_of(unit.exec.as_deref()) else {
        return Found::Refused(Refusal::ExecStart);
    };
    if unit.user.as_deref() != Some(ACCOUNT) {
        return Found::Refused(Refusal::Account);
    }
    if unit.home.as_deref().map(Path::new) != Some(paths.home.as_path()) {
        return Found::Refused(Refusal::Home(paths.home.clone()));
    }
    match (program == paths.current(), update_units) {
        (true, true) => Found::Bootstrapped,
        (true, false) => Found::Partial,
        (false, _) => Found::Legacy { program },
    }
}

/// The names of the directives of `legacy` that `new` does not hold with the same value, without
/// `ExecStart`: the changes that a person made by hand, which the operator moves into a drop-in.
/// Only names, so no value (a secret in an `Environment=`) reaches the output (LOG-007), and only
/// a name of the form of a directive (`[A-Z][A-Za-z0-9]+`): the text before `=` of any other line
/// can be a value, so it is not named (U11 final pass, B10).
#[must_use]
pub fn dropped(legacy: &str, new: &str) -> Vec<String> {
    let kept: Vec<String> = logical_lines(new)
        .iter()
        .map(|line| line.trim().to_owned())
        .collect();
    let mut names: Vec<String> = Vec::new();
    for line in logical_lines(legacy) {
        let line = line.trim();
        let Some((key, _)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let directive = is_directive_name(key) && key != "ExecStart";
        if directive && !kept.iter().any(|other| other == line) && !names.iter().any(|n| n == key) {
            names.push(key.to_owned());
        }
    }
    names
}

/// Whether `key` has the form of the name of a systemd directive: `[A-Z][A-Za-z0-9]+`.
fn is_directive_name(key: &str) -> bool {
    let mut characters = key.chars();
    characters
        .next()
        .is_some_and(|first| first.is_ascii_uppercase())
        && key.len() > 1
        && characters.all(|character| character.is_ascii_alphanumeric())
}
