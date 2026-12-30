use crate::{
    Error, Journal, Name, Progress, Record, Result, State,
    record::{SCHEMA, SavedProgress},
    replace::{Keep, replace},
};
use std::{
    fs::File,
    io,
    time::{Duration, Instant},
};

const PROGRESS_PAUSE: Duration = Duration::from_secs(1);

/// The end of a job that could not be saved. The worker still has the job: end it again when the
/// cause is gone. Without that, the job counts as interrupted.
#[derive(Debug, thiserror::Error)]
#[error("The end of the job could not be saved.")]
pub struct Unfinished {
    pub worker: Box<Worker>,
    #[source]
    pub error: Error,
}

type End = std::result::Result<Record, Unfinished>;

/// The right to work on one job. When it goes away without a result, also because the program is
/// killed, the job counts as interrupted.
#[derive(Debug)]
pub struct Worker {
    journal: Journal,
    record: Record,
    progress_at: Option<Instant>,
    _held: File,
}

impl Worker {
    pub(crate) fn new(journal: Journal, record: Record, held: File) -> Self {
        Self {
            journal,
            record,
            progress_at: None,
            _held: held,
        }
    }

    #[must_use]
    pub fn record(&self) -> &Record {
        &self.record
    }

    /// Save the step that starts now, and whether a person may stop the job during it.
    ///
    /// # Errors
    /// The record cannot be saved. The step must then not start.
    pub fn step(&mut self, step: Name, can_cancel: bool, now: u64) -> Result<()> {
        self.record = self.journal.change(self.record.id, now, |record| {
            running(record)?;
            record.step = Some(step);
            record.can_cancel = can_cancel;
            Ok(())
        })?;
        self.progress_at = None;
        Ok(())
    }

    /// Show how far the step is. It writes at most once a second and does not wait for the disk.
    /// Returns whether it wrote. A failure here is no reason to stop the work.
    ///
    /// # Errors
    /// The progress cannot be written.
    pub fn progress(&mut self, progress: Progress, at: Instant) -> Result<bool> {
        let early = |last| at.saturating_duration_since(last) < PROGRESS_PAUSE;
        if self.progress_at.is_some_and(early) {
            return Ok(false);
        }
        self.progress_at = Some(at);
        let saved = SavedProgress {
            schema: SCHEMA,
            step: self.record.step.clone(),
            progress,
        };
        let bytes = serde_json::to_vec(&saved).map_err(io::Error::from)?;
        let path = self.journal.progress_path(self.record.id);
        replace(&path, &bytes, Keep::UntilRestart)?;
        Ok(true)
    }

    /// Whether a person asked to stop the job. Ask at each place where the work can stop.
    ///
    /// # Errors
    /// The record cannot be read.
    pub fn cancel_requested(&self) -> Result<bool> {
        Ok(self.journal.get(self.record.id)?.cancel_requested)
    }

    /// Stop until a person acts. [`Journal::start`] goes on with the job.
    ///
    /// # Errors
    /// The record cannot be saved.
    pub fn wait(self, step: Name, now: u64) -> End {
        self.end(now, |record| {
            record.state = State::Waiting;
            record.step = Some(step);
            Ok(())
        })
    }

    /// # Errors
    /// The record cannot be saved, for example because the disk is full.
    pub fn succeed(self, now: u64) -> End {
        self.end(now, |record| {
            record.state = State::Succeeded;
            Ok(())
        })
    }

    /// # Errors
    /// The record cannot be saved, for example because the disk is full.
    pub fn fail(self, code: Name, now: u64) -> End {
        self.end(now, |record| {
            record.state = State::Failed;
            record.error = Some(code);
            Ok(())
        })
    }

    /// The work stopped because a person asked for it.
    ///
    /// # Errors
    /// Nobody asked for it, or the record cannot be saved.
    pub fn cancelled(self, now: u64) -> End {
        self.end(now, |record| {
            if !record.cancel_requested {
                return Err(Error::NotAllowed(record.state));
            }
            record.state = State::Cancelled;
            Ok(())
        })
    }

    fn end(self, now: u64, edit: impl FnOnce(&mut Record) -> Result<()>) -> End {
        let saved = self.journal.finish(self.record.id, now, |record| {
            running(record)?;
            edit(record)
        });
        saved.map_err(|error| Unfinished {
            worker: Box::new(self),
            error,
        })
    }
}

fn running(record: &Record) -> Result<()> {
    if record.state == State::Running {
        Ok(())
    } else {
        Err(Error::NotAllowed(record.state))
    }
}
