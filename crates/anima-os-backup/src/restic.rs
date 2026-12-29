//! What this server asks of restic. There is no call that forgets or deletes a copy: that is a
//! separate, protected cleanup. Only [`Repository::create`] can make a repository.
use std::{
    ffi::OsString,
    fs,
    path::{Component, Path, PathBuf},
    sync::atomic::AtomicBool,
    time::Duration,
};

use crate::{
    drive::{Drive, DriveId, Mounts},
    failure::{Failure, Reason},
    manifest::Manifest,
    place::{Location, Place},
    process::{self, Ended, Invocation, Stopped},
    report::{self, CheckSummary, Copied, CopySummary, Initialized, Progress, StoredCopy},
    thing::Thing,
};

mod contents;
mod restore;

const MINUTE: Duration = Duration::from_secs(60);
const HOUR: Duration = Duration::from_secs(3600);
const MESSAGE: usize = 1024 * 1024;
/// restic writes the list of all copies as one line.
const LIST: usize = 64 * 1024 * 1024;

/// restic, and the private folder for its cache and temporary files.
#[derive(Debug, Clone)]
pub struct Engine {
    program: PathBuf,
    cache: PathBuf,
    mounts: Mounts,
}

/// The copies at one place. A true `cancel` stops the running request.
pub struct Repository<'a> {
    engine: &'a Engine,
    place: &'a Place,
    cancel: &'a AtomicBool,
}

pub struct CopySource<'a> {
    /// What the copy holds and what was left out.
    pub manifest: &'a Manifest,
    /// Where the manifest is written, to travel in the copy.
    pub manifest_file: &'a Path,
    pub server: &'a str,
    /// The snapshot parts, at the same paths each time, so that restic finds unchanged files.
    pub paths: &'a [PathBuf],
    pub limit: Duration,
}

impl Engine {
    #[must_use]
    pub fn new(program: PathBuf, cache: PathBuf) -> Self {
        Self::with_mounts(program, cache, Mounts::default())
    }

    #[must_use]
    pub const fn with_mounts(program: PathBuf, cache: PathBuf, mounts: Mounts) -> Self {
        Self {
            program,
            cache,
            mounts,
        }
    }

    /// The drive that holds `folder`, to store with a new place.
    ///
    /// # Errors
    /// The folder is on the system disk, where the cache is, or its drive has no identifier.
    pub fn drive(&self, folder: &Path) -> Result<DriveId, Failure> {
        self.mounts.drive(folder, &self.cache)
    }

    #[must_use]
    pub const fn at<'a>(&'a self, place: &'a Place, cancel: &'a AtomicBool) -> Repository<'a> {
        Repository {
            engine: self,
            place,
            cancel,
        }
    }
}

impl Repository<'_> {
    /// Makes a new, empty repository and returns its identifier.
    ///
    /// # Errors
    /// The place is away or is not empty, or restic fails.
    pub fn create(&self) -> Result<String, Failure> {
        self.right_drive()?;
        self.place.vacant()?;
        let mut made = None;
        let ended = self.run(Request::short(vec!["init".into()]), &mut |line| {
            made = report::message::<Initialized>(line, "initialized").or(made.take());
        })?;
        done(&ended, Reason::TargetAway)?;
        made.map(|repository| repository.id).ok_or(UNEXPECTED)
    }

    fn ready(&self) -> Result<(), Failure> {
        self.right_drive()?;
        self.place.ready()
    }

    /// With the drive gone, its folder is on the system disk, or a different drive is there.
    fn right_drive(&self) -> Result<(), Failure> {
        match &self.place.location {
            Location::Folder {
                folder,
                drive: Drive::Named(drive),
            } if self.engine.drive(folder).ok().as_ref() != Some(drive) => {
                Err(Reason::TargetAway.into())
            }
            _ => Ok(()),
        }
    }

    /// Stores a copy. It is complete only when restic read every file and nothing was left out by
    /// accident.
    ///
    /// # Errors
    /// The place is away, or no copy was stored.
    pub fn copy(
        &self,
        source: &CopySource<'_>,
        progress: &mut dyn FnMut(Progress),
    ) -> Result<Copied, Failure> {
        self.ready()?;
        let mut arguments: Vec<OsString> = vec![
            "backup".into(),
            "--tag".into(),
            source.manifest.thing.to_string().into(),
            "--host".into(),
            server_name(source.server)?.into(),
            "--".into(),
        ];
        if source.paths.is_empty() || !source.paths.iter().all(|path| path.is_absolute()) {
            return Err(Failure::refused("The paths to copy are not valid."));
        }
        // restic before 0.19.0 leaves out a path that is missing and still reports success.
        if source
            .paths
            .iter()
            .any(|path| fs::symlink_metadata(path).is_err())
        {
            return Err(Failure::new(
                Reason::Incomplete,
                "A part to copy is missing.",
            ));
        }
        source.manifest.write(source.manifest_file)?;
        arguments.push(source.manifest_file.into());
        arguments.extend(source.paths.iter().map(|path| path.clone().into()));
        let request = Request {
            limit: source.limit,
            ..Request::short(arguments)
        };
        let mut summary = None;
        let ended = self.run(request, &mut |line| {
            if let Some(step) = report::progress(line) {
                progress(step);
            } else if let Some(found) = report::message::<CopySummary>(line, "summary") {
                summary = Some(found);
            }
        })?;
        let all_read = ended.status == Some(0);
        if !(all_read || ended.status == Some(3) && summary.is_some()) {
            done(&ended, Reason::Incomplete)?;
        }
        let summary = summary.ok_or(UNEXPECTED)?;
        Ok(Copied {
            copy: summary.snapshot_id,
            files: summary.total_files_processed,
            bytes: summary.total_bytes_processed,
            added: summary.data_added_packed,
            unreadable: ended.complaints.errors,
            complete: all_read && ended.complaints.errors == 0 && source.manifest.is_complete(),
        })
    }

    /// Lists the copies, oldest first, of one thing or of all things.
    ///
    /// # Errors
    /// The place is away or the key is refused.
    pub fn copies(&self, thing: Option<&Thing>) -> Result<Vec<StoredCopy>, Failure> {
        self.ready()?;
        let mut arguments = vec!["snapshots".into()];
        if let Some(thing) = thing {
            arguments.extend(["--tag".into(), thing.to_string().into()]);
        }
        let request = Request {
            line_limit: LIST,
            ..Request::short(arguments)
        };
        let mut found = None;
        let ended = self.run(request, &mut |line| {
            found = report::snapshots(line).or(found.take());
        })?;
        done(&ended, Reason::TargetAway)?;
        let mut copies = found.ok_or(UNEXPECTED)?;
        copies.sort_by_key(|copy| copy.at);
        Ok(copies)
    }

    /// Checks the structure of the repository, and reads back one part of `parts` of its contents.
    ///
    /// # Errors
    /// The place is away or in use, or the check found damage.
    pub fn check(&self, (part, parts): (u32, u32)) -> Result<(), Failure> {
        if part == 0 || part > parts {
            return Err(Failure::refused("The part to check is not valid."));
        }
        self.ready()?;
        match self.check_once((part, parts)) {
            Err(failure) if failure.reason == Reason::Busy => {
                // A copy that lost its power leaves a lock, and only a check minds it. This
                // removes a lock only when its program is gone or did not renew it for 30 minutes.
                let ended = self.run(Request::short(vec!["unlock".into()]), &mut |_| ())?;
                done(&ended, Reason::TargetAway)?;
                self.check_once((part, parts))
            }
            result => result,
        }
    }

    fn check_once(&self, (part, parts): (u32, u32)) -> Result<(), Failure> {
        let request = Request {
            limit: 24 * HOUR,
            ..Request::short(vec![
                "check".into(),
                format!("--read-data-subset={part}/{parts}").into(),
            ])
        };
        let mut summary = None;
        let ended = self.run(request, &mut |line| {
            summary = report::message::<CheckSummary>(line, "summary").or(summary.take());
        })?;
        // restic also counts "in use" as an error of the check, so the status decides first.
        let found = summary.as_ref().map_or(0, |summary| summary.num_errors);
        if ended.stopped.is_none() && ended.status == Some(1) && found > 0 {
            return Err(Reason::CheckFailed.into());
        }
        done(&ended, Reason::Incomplete)?;
        summary.map(drop).ok_or(UNEXPECTED)
    }

    fn run(&self, request: Request, on_line: &mut dyn FnMut(&[u8])) -> Result<Ended, Failure> {
        let mut arguments = vec!["--json".into()];
        arguments.extend(request.arguments);
        let mut environment = self.place.environment();
        environment.extend([
            ("RESTIC_CACHE_DIR", self.engine.cache.clone().into()),
            ("TMPDIR", self.engine.cache.clone().into()),
            ("RESTIC_PROGRESS_FPS", "1".into()),
        ]);
        let invocation = Invocation {
            program: &self.engine.program,
            arguments,
            environment,
            limit: request.limit,
            grace: Duration::from_secs(20),
            line_limit: request.line_limit,
        };
        process::run(invocation, self.cancel, on_line)
            .map_err(|_| Failure::internal("The copy program could not run."))
    }
}

const UNEXPECTED: Failure =
    Failure::internal("The copy program gave an answer that is not understood.");

struct Request {
    arguments: Vec<OsString>,
    limit: Duration,
    line_limit: usize,
}

impl Request {
    const fn short(arguments: Vec<OsString>) -> Self {
        Self {
            arguments,
            limit: MINUTE.saturating_mul(5),
            line_limit: MESSAGE,
        }
    }
}

/// A run that finished before the stop reached it is still a success.
fn done(ended: &Ended, at_time_limit: Reason) -> Result<(), Failure> {
    let reason = match ended.stopped {
        _ if ended.status == Some(0) => return Ok(()),
        Some(Stopped::Cancelled) => Reason::Cancelled,
        Some(Stopped::TimeLimit) => at_time_limit,
        Some(Stopped::TooMuchOutput) => return Err(UNEXPECTED),
        None if ended.complaints.no_space => Reason::NoSpace,
        None => Reason::of_restic(ended.status),
    };
    Err(reason.into())
}

fn server_name(name: &str) -> Result<&str, Failure> {
    let plain = !name.is_empty()
        && name.len() <= 64
        && !name.starts_with('-')
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
    plain
        .then_some(name)
        .ok_or(Failure::refused("The server name is not valid."))
}

/// An absolute path with no step up, so that a restore cannot leave its folder.
fn clean(path: &str) -> Result<&Path, Failure> {
    let path = Path::new(path);
    let plain = path
        .components()
        .all(|part| matches!(part, Component::RootDir | Component::Normal(_)));
    (path.is_absolute() && plain)
        .then_some(path)
        .ok_or(Failure::refused("The path in the copy is not valid."))
}
