//! Reads the session files of Claude Code, Codex and Grok (AU-20) of the user the daemon runs as, in
//! their usual folders and in the folder of each account profile of the runner (AU-18), and gives the session
//! days whose files changed (AIS-018, AIS-022 to AIS-024, K8 Section 4). This is the I/O edge; the
//! lines are read by `daemon_core::agent_usage`.
//!
//! Each file is read from where the last read stopped, and not at all while its size and
//! modification time stay the same (AIS-001). A file is decided on as soon as it names its
//! working folder: a session of an excluded folder or repository is read no further, and none
//! of its counts is kept (AIS-008, AIS-023). Nothing read is logged.

mod files;
#[cfg(unix)]
pub(crate) use files::open_no_link;
mod git;
#[cfg(all(test, unix))]
mod grok_tests;
mod lines;
#[cfg(all(test, unix))]
mod profile_tests;
mod session_folders;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use daemon_core::agent_usage::{Session, SessionDay, Source, Tally, root_thread};

use crate::config::agent_usage::UsageSettings;
use crate::config::home::HOME_VARIABLE;
use crate::units::plan::SYSTEM_HOME;
use files::{Found, Stamp};
use git::Bounds;
use git::Repository;

/// The most working folders whose repository is remembered between reads.
const MAX_REMEMBERED: usize = 4096;

/// The home folder whose sessions this daemon reads: `HOME`, unless the daemon runs as the
/// systemd system unit, which sets `ANIMA_DAEMON_HOME` and has its state folder as `HOME`, and
/// cannot see a user's files (AIS-024). `None` then, and when `HOME` is not an absolute path.
#[must_use]
pub fn user_home(env: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    if env(HOME_VARIABLE).as_deref() == Some(SYSTEM_HOME) {
        return None;
    }
    let home = PathBuf::from(env(if cfg!(windows) { "USERPROFILE" } else { "HOME" })?);
    (home.is_absolute() && home != Path::new(SYSTEM_HOME)).then_some(home)
}

/// Resolves the session exclusion across its working folder and main repository.
#[cfg(unix)]
pub(crate) fn shared_repository(
    home: &Path,
    folder: &Path,
    settings: &UsageSettings,
) -> Option<Repository> {
    if settings.off
        || settings.excludes(&[folder], None) && settings.excluded_repositories.is_empty()
    {
        return None;
    }
    let real_home = std::fs::canonicalize(home).unwrap_or_else(|_| home.to_path_buf());
    let current = std::fs::canonicalize(folder).unwrap_or_else(|_| folder.to_path_buf());
    let bounds = Bounds {
        home,
        real_home: &real_home,
        macos: cfg!(target_os = "macos"),
    };
    let repo = git::repository(&current, &bounds);
    let mut folders = vec![folder, current.as_path()];
    folders.extend(repo.main.as_deref());
    (!settings.excludes(&folders, repo.name.as_deref())).then_some(repo)
}

/// The session files followed so far, and the repositories of their folders.
pub struct AgentSessions {
    home: PathBuf,
    /// The home folder with its links resolved (the home folder itself when it cannot be).
    real_home: PathBuf,
    macos: bool,
    settings: UsageSettings,
    /// The folder of the threads of the runner, whose record names the account profiles.
    runner: Option<PathBuf>,
    /// The configuration folder of Grok: `GROK_HOME`, else `~/.grok` (AU-20).
    grok: PathBuf,
    followed: HashMap<PathBuf, Followed>,
    repositories: HashMap<String, Repository>,
}

/// One file: where the last read stopped and what it counted.
struct Followed {
    found: Found,
    offset: u64,
    tally: Tally,
    verdict: Verdict,
}

/// Whether a file's session may be counted, known once the file names its working folder.
/// Nothing of a file is sent before it is `Counted` (AIS-023).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Unknown,
    Counted,
    Excluded,
}

impl AgentSessions {
    #[must_use]
    pub fn new(home: PathBuf, macos: bool, settings: UsageSettings) -> Self {
        let real_home = std::fs::canonicalize(&home).unwrap_or_else(|_| home.clone());
        Self {
            grok: home.join(".grok"),
            home,
            real_home,
            macos,
            settings,
            runner: None,
            followed: HashMap::new(),
            repositories: HashMap::new(),
        }
    }

    /// Also reads the folder of each account profile that the record of the runner in `threads`
    /// names (R-784, AU-18).
    #[must_use]
    pub fn with_profiles_of(mut self, threads: PathBuf) -> Self {
        self.runner = Some(threads);
        self
    }

    /// Reads the sessions of Grok in `folder`, the folder that `GROK_HOME` names (AU-20).
    #[must_use]
    pub fn with_grok_home(mut self, folder: PathBuf) -> Self {
        self.grok = folder;
        self
    }

    /// The configuration folder of Grok: `GROK_HOME` when it is absolute, else `~/.grok` (AU-20,
    /// AU-21).
    #[must_use]
    pub fn grok_home(&self) -> &Path {
        &self.grok
    }

    /// Whether the operator's settings send the accounts of the programs (THR-149, on by default).
    #[must_use]
    pub const fn sends_accounts(&self) -> bool {
        self.settings.send_accounts
    }

    /// Reads what changed since the last scan and gives every session day of each session one
    /// of whose files changed. Blocking; it ends early when `stopping` is set.
    pub fn scan(&mut self, stopping: &AtomicBool) -> Vec<SessionDay> {
        let profiles = self
            .runner
            .as_deref()
            .map_or_default(session_folders::profiles);
        let bounds = Bounds {
            home: &self.home,
            real_home: &self.real_home,
            macos: self.macos,
        };
        let folders = session_folders::session_folders(&bounds, &self.grok, &profiles);
        let found = files::find(&folders);
        let present: HashSet<&Path> = found.iter().map(|file| file.path.as_path()).collect();
        self.followed
            .retain(|path, _| present.contains(path.as_path()));
        let mut changed = HashSet::new();
        for file in found {
            if stopping.load(Ordering::Relaxed) {
                return Vec::new();
            }
            let path = file.path.clone();
            if self.read(file, stopping) {
                changed.insert(path);
            }
        }
        self.session_days(&changed)
    }

    /// Reads the new lines of `file`; whether it gave anything new to count.
    fn read(&mut self, file: Found, stopping: &AtomicBool) -> bool {
        let followed = self
            .followed
            .entry(file.path.clone())
            .or_insert_with(|| Followed::new(&file));
        // The folder of a path can become a profile's, or stop being one, between two scans.
        followed.found.profile.clone_from(&file.profile);
        let stamp: Stamp = file.stamp;
        if followed.offset > 0 && followed.found.stamp == stamp {
            return false;
        }
        if stamp.size < followed.offset {
            *followed = Followed::new(&file);
        }
        followed.found = file;
        if followed.verdict == Verdict::Excluded {
            return false;
        }
        let bounds = Bounds {
            home: &self.home,
            real_home: &self.real_home,
            macos: self.macos,
        };
        let (settings, repositories) = (&self.settings, &mut self.repositories);
        let verdict = &mut followed.verdict;
        let mut halt = |tally: &Tally| {
            if *verdict == Verdict::Unknown
                && let Some(cwd) = tally.cwd()
            {
                *verdict = decide(cwd, settings, repositories, &bounds);
            }
            *verdict == Verdict::Excluded || stopping.load(Ordering::Relaxed)
        };
        let before = followed.offset;
        let read = lines::read_new(&followed.found.path, before, &mut followed.tally, &mut halt);
        if followed.verdict == Verdict::Excluded {
            followed.tally = Tally::new(followed.found.source);
            return false;
        }
        match read {
            Ok(offset) => {
                followed.offset = offset;
                offset != before
            }
            Err(error) => {
                tracing::debug!(kind = %error.kind(), "a session file could not be read");
                false
            }
        }
    }

    /// The session days of each session with a file in `changed`: a Claude Code session is
    /// named by its file, a Codex one by the root of its thread's chain.
    fn session_days(&self, changed: &HashSet<PathBuf>) -> Vec<SessionDay> {
        let parents: HashMap<&str, &str> = self
            .followed
            .values()
            .filter_map(|file| match file.tally.thread()? {
                (own, Some(parent)) => Some((own, parent)),
                (_, None) => None,
            })
            .collect();
        // A file whose folder is not known yet may still name an excluded one.
        let counted: Vec<(&PathBuf, &Followed, &str)> = self
            .followed
            .iter()
            .filter(|(_, file)| file.verdict == Verdict::Counted)
            .filter_map(|(path, file)| {
                let id = match (&file.found.session, file.tally.thread()) {
                    (Some(id), _) => id.as_str(),
                    (None, Some((own, _))) => root_thread(own, |id| parents.get(id).copied()),
                    (None, None) => return None,
                };
                Some((path, file, id))
            })
            .collect();
        // Each session counts in one folder only (AU-18).
        let mut owners: HashMap<(Source, &str), Option<&str>> = HashMap::new();
        for (_, file, id) in &counted {
            let profile = file.found.profile.as_deref();
            let owner = owners.entry((file.found.source, id)).or_insert(profile);
            if session_folders::counts_first(profile, *owner) {
                *owner = profile;
            }
        }
        let mut sessions: BTreeMap<(Source, &str), Group> = BTreeMap::new();
        for (path, file, id) in counted {
            if owners.get(&(file.found.source, id)) != Some(&file.found.profile.as_deref()) {
                continue;
            }
            let group = sessions.entry((file.found.source, id)).or_default();
            group.changed |= changed.contains(path);
            if group.cwd.is_none() || file.found.main {
                group.cwd = file.tally.cwd().or(group.cwd);
            }
            group.tallies.push(&file.tally);
        }
        sessions
            .into_iter()
            .filter(|(_, group)| group.changed)
            .flat_map(|((source, id), group)| {
                let name = group
                    .cwd
                    .and_then(|cwd| self.repositories.get(cwd))
                    .and_then(|repository| repository.name.clone());
                let mut session = Session::new(source, id, name);
                for tally in group.tallies {
                    session.add(tally);
                }
                session.session_days()
            })
            .collect()
    }
}

/// The files of one session.
#[derive(Default)]
struct Group<'a> {
    changed: bool,
    cwd: Option<&'a str>,
    tallies: Vec<&'a Tally>,
}

impl Followed {
    fn new(found: &Found) -> Self {
        let mut tally = Tally::new(found.source);
        if let Some(cwd) = &found.cwd {
            tally.name_folder(cwd);
        }
        Self {
            found: found.clone(),
            offset: 0,
            tally,
            verdict: Verdict::Unknown,
        }
    }
}

/// Whether a session in `cwd` may be counted: not when the folder, the main folder of its
/// repository (each as written and with its links resolved) or the repository is excluded, or
/// when a repository is excluded and this one's name cannot be read. Remembers the repository
/// of `cwd`.
fn decide(
    cwd: &str,
    settings: &UsageSettings,
    repositories: &mut HashMap<String, Repository>,
    bounds: &Bounds,
) -> Verdict {
    if repositories.len() >= MAX_REMEMBERED {
        repositories.clear();
    }
    let folder = Path::new(cwd);
    let repository = repositories
        .entry(cwd.to_owned())
        .or_insert_with(|| git::repository(folder, bounds));
    let mut folders = vec![folder.to_path_buf()];
    folders.extend(repository.main.clone());
    folders.extend(
        daemon_core::agent_usage::repository::claude_worktree_main(folder).map(Path::to_path_buf),
    );
    let resolved: Vec<PathBuf> = folders
        .iter()
        .filter_map(|folder| std::fs::canonicalize(folder).ok())
        .collect();
    folders.extend(resolved);
    let folders: Vec<&Path> = folders.iter().map(PathBuf::as_path).collect();
    if settings.excludes(&folders, repository.name.as_deref()) {
        Verdict::Excluded
    } else {
        Verdict::Counted
    }
}
