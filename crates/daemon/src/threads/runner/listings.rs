//! How the person lists each thread (TH46): pinned, archived, a title of their own, or removed;
//! settled or snoozed (TH61); and the projects that group the threads (TH107). Kept in the record
//! of the runner only; no session file of a program changes.

use agent_threads::control::{
    Change, Listing, ListingChange, Marks, Outcome, ProjectChange, Refusal, RunState, ThreadRow,
    project_changed,
};
use agent_threads::drive::Program;
use uuid::Uuid;

use super::Runner;
use super::record::RecordSave;

/// The most listings the record keeps: a list of threads, not a store of text.
const MAX_LISTINGS: usize = 10_000;

fn session_of(row: &ThreadRow) -> Option<Uuid> {
    row.session.as_deref().and_then(|id| id.parse().ok())
}

impl Runner {
    pub(super) fn projects(&self) -> Outcome {
        Outcome::Projects {
            projects: self.projects.clone(),
        }
    }

    /// Changes the projects, and answers with each project. An added folder must be a folder of
    /// this computer (THR-041); a folder that is gone can still be renamed or removed.
    pub(super) fn change_project(&mut self, change: &ProjectChange) -> Outcome {
        let folder = match change {
            ProjectChange::Add { folder, .. } => {
                match super::start::chosen_folder(folder, self.dir.parent().unwrap_or(&self.dir)) {
                    Ok(real) => real,
                    Err(why) => return Outcome::Refused { why },
                }
            }
            // A folder that is gone is named as it was added.
            other => {
                std::fs::canonicalize(other.folder()).unwrap_or_else(|_| other.folder().clone())
            }
        };
        match project_changed(self.projects.clone(), change, folder) {
            Ok(projects) => {
                self.projects = projects;
                self.save();
                self.projects()
            }
            Err(_) => Outcome::Refused {
                why: Refusal::BadValue,
            },
        }
    }

    /// Each listing that says more than the files.
    pub(super) fn listings(&self) -> Outcome {
        Outcome::Listings {
            listings: self.listings.values().cloned().collect(),
        }
    }

    /// Marks the listing of the session of `thread` as started by Anima (TH61), when its program
    /// said its session and the listing does not say so yet. The mark comes only from the
    /// threads of the runner. Whether the listing changed.
    pub(super) fn mark_started(&mut self, thread: Uuid) -> bool {
        let Some(started) = self.threads.get(&thread) else {
            return false;
        };
        let Some(session) = started
            .row
            .session
            .as_deref()
            .and_then(|id| Uuid::parse_str(id).ok())
        else {
            return false;
        };
        // Claude Code is given its session: a different one it says is not a session that the
        // runner started. Codex names its own.
        if started.row.program == Program::ClaudeCode && session != thread {
            return false;
        }
        if self
            .listings
            .get(&session)
            .is_some_and(|listing| listing.started_by_anima)
        {
            return false;
        }
        if !self.listings.contains_key(&session) && self.listings.len() >= MAX_LISTINGS {
            tracing::warn!(%thread, "the listings are full: a thread that the runner started is not marked");
            return false;
        }
        let listing = self.listings.entry(session).or_insert_with(|| Listing {
            thread: session,
            ..Listing::default()
        });
        listing.started_by_anima = true;
        true
    }

    /// Changes the listing of `thread`, and answers with each listing. New marks are said to each
    /// watcher as the row of the thread, because the daemon publishes when a watch speaks.
    pub(super) fn change_listing(&mut self, thread: Uuid, change: &ListingChange) -> Outcome {
        if *change == ListingChange::Remove {
            return self.remove_listing(thread);
        }
        let before = self.marks_of(thread);
        match self.listing_changed(thread, change) {
            Ok(()) => {
                self.save();
                if self.marks_of(thread) != before {
                    self.publish_row_of(thread);
                }
                self.listings()
            }
            Err(why) => Outcome::Refused { why },
        }
    }

    fn marks_of(&self, listed: Uuid) -> Marks {
        self.listings
            .get(&listed)
            .map_or_default(|listing| listing.marks)
    }

    /// Says the row of the thread that `listed` names, by its own ID or by the ID of its session.
    fn publish_row_of(&mut self, listed: Uuid) {
        let Some(row) = self
            .threads
            .values()
            .map(|each| &each.row)
            .find(|row| row.id == listed || session_of(row) == Some(listed))
        else {
            return;
        };
        let (id, state, row) = (row.id, row.state, Box::new(row.clone()));
        self.note_marks(id);
        self.publish(id, Change::State { state, row });
    }

    /// Tells the thread `id` the time of its newest mark, which can be under its own ID or under
    /// that of its session.
    pub(super) fn note_marks(&mut self, id: Uuid) {
        let Some(thread) = self.threads.get_mut(&id) else {
            return;
        };
        thread.marked = [Some(id), session_of(&thread.row)]
            .into_iter()
            .flatten()
            .filter_map(|name| self.listings.get(&name)?.marks.changed_at())
            .max();
    }

    fn listing_changed(&mut self, thread: Uuid, change: &ListingChange) -> Result<(), Refusal> {
        let listing = self.updated_listing(thread, change)?;
        if listing.is_plain() {
            self.listings.remove(&thread);
        } else {
            self.listings.insert(thread, listing);
        }
        Ok(())
    }

    fn updated_listing(&self, thread: Uuid, change: &ListingChange) -> Result<Listing, Refusal> {
        let listing = self
            .listings
            .get(&thread)
            .cloned()
            .unwrap_or_else(|| Listing {
                thread,
                ..Listing::default()
            })
            .changed(change, chrono::Utc::now())
            .map_err(|_| Refusal::BadValue)?;
        if !self.listings.contains_key(&thread) && self.listings.len() >= MAX_LISTINGS {
            return Err(Refusal::BadValue);
        }
        Ok(listing)
    }

    fn remove_listing(&mut self, thread: Uuid) -> Outcome {
        match self.remove_saved_listing(thread) {
            Ok(()) => self.listings(),
            Err(why) => Outcome::Refused { why },
        }
    }

    /// Save the tombstones and queue removal together before reporting success.
    fn remove_saved_listing(&mut self, thread: Uuid) -> Result<(), Refusal> {
        let listing = self.updated_listing(thread, &ListingChange::Remove)?;
        let canonical = self.stopped_thread_named(thread)?;
        let stored = canonical.and_then(|id| self.threads.remove(&id));
        let mut before = vec![(thread, self.listings.insert(thread, listing))];
        if let Some(row) = stored.as_ref().map(|started| &started.row) {
            let session = row.session.as_deref().and_then(|id| id.parse().ok());
            for id in [Some(row.id), session].into_iter().flatten() {
                if before.iter().all(|(changed, _)| *changed != id) {
                    let removed = Listing {
                        thread: id,
                        removed: true,
                        started_by_anima: true,
                        ..Listing::default()
                    };
                    before.push((id, self.listings.insert(id, removed)));
                }
            }
        }
        let saved = self.save_record();
        if matches!(saved, RecordSave::NotInstalled) {
            if let Some(stored) = stored {
                self.threads.insert(stored.row.id, stored);
            }
            for (id, listing) in before {
                if let Some(listing) = listing {
                    self.listings.insert(id, listing);
                } else {
                    self.listings.remove(&id);
                }
            }
        } else if let Some(id) = canonical {
            self.terminals.close_thread(id);
            self.read_up_to.remove(&id);
            self.attached.forget(id);
            super::record::transcript::forget(&self.dir, id);
        }
        match saved {
            RecordSave::Synced => Ok(()),
            RecordSave::NotInstalled | RecordSave::Unsynced => Err(Refusal::CannotChange {
                said: "Anima could not confirm removal on disk. Check the runner's storage and try again.".into(),
            }),
        }
    }

    fn stopped_thread_named(&self, thread: Uuid) -> Result<Option<Uuid>, Refusal> {
        let named = thread.to_string();
        let matching = |started: &&super::thread::Thread| {
            started.row.session.as_deref() == Some(named.as_str())
        };
        let mut sessions = self.threads.values().filter(matching);
        if sessions
            .clone()
            .any(|started| started.row.state != RunState::Stopped)
        {
            return Err(Refusal::Running);
        }
        if let Some(started) = self.threads.get(&thread) {
            return if started.row.state == RunState::Stopped {
                Ok(Some(thread))
            } else {
                Err(Refusal::Running)
            };
        }
        let unique = sessions.next().map(|started| started.row.id);
        if sessions.next().is_some() {
            return Err(Refusal::CannotChange {
                said: "Choose the exact thread to remove. More than one thread uses this session."
                    .into(),
            });
        }
        Ok(unique)
    }
}
