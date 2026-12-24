//! The references of this computer's sessions (K8 Section 13.1): read from the start and the end
//! of each session file, at most [`MOST_GLANCED`] files, the newest first, and sent to the pusher
//! each time the list changes, with a revision that only grows.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use agent_threads::sessions::files::{self, SessionFile};
use agent_threads::sessions::references::{clean_title, newest, reference};
use chrono::{DateTime, Utc};
use daemon_core::wire::{SessionReference, SessionReferences};
use redaction::redact_document;
use tokio::sync::mpsc;
use tokio::time::MissedTickBehavior;

use super::{Project, project, sharing_settings};
use crate::config::{agent_usage::UsageSettings, home::Home};
use crate::push::Event;
use crate::runtime::thread_sync::next_revision;

/// How often the list is read again: the freshness of the list of Code (THR-058).
const EVERY: Duration = Duration::from_secs(30);

/// The most session files read for one list, the last changed first: the newest by activity
/// are among them, and a home with many sessions costs a bounded read.
pub(super) const MOST_GLANCED: usize = 1024;

/// The most working folders whose project is remembered.
const MOST_PROJECTS: usize = 4096;

/// The private file of the revision of the list.
const REVISION: &str = "session-references-revision";

/// What a glance of one file gave: its reference with no project, and its working folder.
#[derive(Clone)]
struct Glanced {
    reference: SessionReference,
    folder: Option<String>,
}

/// The session files read so far, by their path and the time they last changed, and the
/// project of each working folder under the settings it was decided with.
pub(super) struct Scanner {
    user: PathBuf,
    glanced: HashMap<PathBuf, (Option<SystemTime>, Option<Glanced>)>,
    projects: HashMap<String, Project>,
    settings: Option<UsageSettings>,
}

impl Scanner {
    pub(super) fn new(user: PathBuf) -> Self {
        Self {
            user,
            glanced: HashMap::new(),
            projects: HashMap::new(),
            settings: None,
        }
    }

    /// The references that `settings` let the hub have: none when they are absent. Blocking.
    pub(super) fn scan(&mut self, settings: Option<&UsageSettings>) -> Vec<SessionReference> {
        let Some(settings) = settings else {
            self.glanced.clear();
            self.projects.clear();
            return Vec::new();
        };
        if self.settings.as_ref() != Some(settings) || self.projects.len() >= MOST_PROJECTS {
            self.projects.clear();
            self.settings = Some(settings.clone());
        }
        let found: Vec<SessionFile> = files::find(&self.user)
            .into_iter()
            .take(MOST_GLANCED)
            .collect();
        let present: HashSet<&PathBuf> = found.iter().map(|file| &file.path).collect();
        self.glanced.retain(|path, _| present.contains(path));
        let mut rows = Vec::new();
        for file in &found {
            let Some(glanced) = self.glance(file) else {
                continue;
            };
            let Project::Shared(repository) = self.project(glanced.folder.as_deref(), settings)
            else {
                continue;
            };
            rows.push(SessionReference {
                repository,
                ..glanced.reference
            });
        }
        newest(rows)
    }

    fn glance(&mut self, file: &SessionFile) -> Option<Glanced> {
        if let Some((modified, glanced)) = self.glanced.get(&file.path)
            && *modified == file.modified
            && file.modified.is_some()
        {
            return glanced.clone();
        }
        let glanced = files::glance(file).ok().and_then(|thread| {
            let changed = file.modified.map(DateTime::<Utc>::from);
            let mut reference = reference(file.source, &thread, changed)?;
            // A title may be the first line of a prompt (OD-THR13): a secret in it is redacted
            // as in the content of a transcript.
            reference.title = clean_title(&redact_document(&reference.title));
            Some(Glanced {
                reference,
                folder: thread.folder,
            })
        });
        self.glanced
            .insert(file.path.clone(), (file.modified, glanced.clone()));
        glanced
    }

    fn project(&mut self, folder: Option<&str>, settings: &UsageSettings) -> Project {
        let Some(folder) = folder else {
            return project(&self.user, None, settings);
        };
        self.projects
            .entry(folder.to_owned())
            .or_insert_with(|| project(&self.user, Some(folder), settings))
            .clone()
    }
}

/// Reads the list each [`EVERY`] and sends it to the pusher when it changed. Ends when the pusher
/// is gone.
pub(super) async fn publish(home: Home, events: mpsc::Sender<Event>, user: PathBuf) {
    let mut ticks = tokio::time::interval(EVERY);
    ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut scanner = Scanner::new(user);
    let mut last: Option<Vec<SessionReference>> = None;
    loop {
        ticks.tick().await;
        let reading = home.clone();
        let Ok((back, rows)) = tokio::task::spawn_blocking(move || {
            let mut rows = scanner.scan(sharing_settings(&reading).as_ref());
            if let Ok(routes) = crate::threads::runner::record::Routes::read(reading.dir()) {
                for row in &mut rows {
                    row.local_model = routes.model(&row.program, &row.id).map(str::to_owned);
                }
            } else {
                rows.clear();
            }
            (scanner, rows)
        })
        .await
        else {
            return;
        };
        scanner = back;
        if last.as_ref() == Some(&rows) {
            continue;
        }
        let Some(revision) = next_revision(&home, REVISION) else {
            continue;
        };
        let references = SessionReferences {
            revision,
            sessions: rows.clone(),
        };
        if events
            .send(Event::SessionReferences(references))
            .await
            .is_err()
        {
            return;
        }
        last = Some(rows);
    }
}
