//! One native attempt of a job, from its folder to its clean-up (PRO-066, PRO-068): the build user
//! runs the fixed steps in the job folder, under the sandbox profile and in the lower limits of the
//! hub and the machine; the program ends each process of the build user at the first limit or stop,
//! and deletes the job folder, the home folder and the temporary folders after each end.

use std::{
    fs::DirBuilder,
    io,
    os::unix::{fs::DirBuilderExt as _, process::CommandExt as _},
    path::{Path, PathBuf},
    process::{ExitStatus, Stdio},
    time::Duration,
};

use daemon_core::work::{
    container::JobLimits,
    native::{self, HOME, JOBS, SOCKET, Walls},
    socket::{Cleaned, Deleted, Ending, Job, Purpose, Steps, Told},
    steps::{EXIT_MISMATCH, RUNNER_JOB_STARTED, SECRETS},
};
use tokio::{
    process::Child,
    sync::{mpsc, watch},
    task::JoinHandle,
    time::{Instant, sleep_until},
};
use zeroize::Zeroizing;

use super::{
    Context,
    clean::{self, end_processes},
    firewall,
    limits::{self, EXIT_LIMITS, SHELL},
};
use crate::{folder::private_file, output};

/// How often the program measures the memory and the folders of a job.
const MEASURE_EVERY: Duration = Duration::from_secs(10);

/// How long the start shell may take to end after each process of the build user was ended.
const STOP_WAIT: Duration = Duration::from_secs(30);

/// The file of the steps in the job folder.
const STEPS: &str = ".anima/steps";

const SANDBOX_EXEC: &str = "/usr/bin/sandbox-exec";

pub struct Attempt {
    folder: PathBuf,
    /// The home folder and the temporary folders of the build user.
    writable: Vec<PathBuf>,
    profile: String,
    environment: Vec<(&'static str, String)>,
    limits: JobLimits,
    secrets: Vec<Purpose>,
    waits: bool,
    started: bool,
}

fn directory(path: &Path) -> io::Result<()> {
    DirBuilder::new().mode(0o700).create(path)
}

/// Makes the job folder of root with its steps; the build user gets it only at the run, so that
/// no process of that user can change it while it is made.
fn make_folder(job: &Job, script: &str) -> io::Result<PathBuf> {
    let folder = Path::new(JOBS).join(native::folder_name(job.id, job.attempt));
    directory(&folder)?;
    directory(&folder.join(".anima"))?;
    directory(&folder.join(SECRETS))?;
    private_file(&folder.join(STEPS), 0o400, script.as_bytes())?;
    Ok(folder)
}

/// Whether the sandbox of macOS takes `profile` for the build user.
fn profile_holds(context: &Context, profile: &str) -> bool {
    let mut check = context.user.command(SANDBOX_EXEC);
    check
        .args(["-p", profile, "/usr/bin/true"])
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    check.status().is_ok_and(|status| status.success())
}

/// Makes the job folder with its steps and the profile of the job; `None` when the steps do not
/// hold, the folder cannot be made, or the sandbox refuses the profile, and the daemon refuses the
/// job with `no_isolation`.
#[must_use]
pub fn prepare(context: &Context, job: &Job) -> Option<Attempt> {
    let (script, environment) = native::steps_of(&job.steps, std::env::consts::ARCH)?;
    let mut writable = vec![PathBuf::from(HOME)];
    writable.extend(clean::user_folders(context)?);
    let folder = make_folder(job, script).ok()?;
    let walls = Walls {
        job: folder.clone(),
        writable: writable.clone(),
        hidden: context.hidden.clone(),
        sockets: vec![PathBuf::from(SOCKET)],
    };
    let attempt = Attempt {
        folder,
        writable,
        profile: native::profile(&walls).unwrap_or_default(),
        environment,
        limits: job.limits.within(&context.settings.limits),
        secrets: job.secrets.clone(),
        waits: matches!(job.steps, Steps::Runner { .. }),
        started: false,
    };
    if attempt.profile.is_empty() || !profile_holds(context, &attempt.profile) {
        let _ = std::fs::remove_dir_all(&attempt.folder);
        return None;
    }
    Some(attempt)
}

/// The start shell, the lines of its output, and where they go.
struct Process {
    child: Child,
    output: mpsc::Receiver<String>,
    lines: mpsc::Sender<Told>,
}

enum Turn {
    Exited(io::Result<ExitStatus>),
    Line(String),
    End(Ending),
    Measure,
}

impl Attempt {
    #[must_use]
    pub fn needs(&self, purpose: Purpose) -> bool {
        self.secrets.contains(&purpose)
    }

    /// Writes the value of one secret where its step reads it (K10 Section 8). The value never
    /// goes on a command line or in a log.
    ///
    /// # Errors
    /// When the file cannot be written, or exists.
    pub fn secret(&self, purpose: Purpose, value: &Zeroizing<Vec<u8>>) -> io::Result<()> {
        private_file(
            &self.folder.join(SECRETS).join(purpose.as_str()),
            0o600,
            value,
        )
    }

    /// The start shell of the job, as the build user, in a process group of its own.
    fn command(&self, context: &Context) -> tokio::process::Command {
        let mut shell = context.user.command(SHELL);
        let temporary = self
            .writable
            .get(1)
            .map_or(Path::new(HOME), PathBuf::as_path);
        shell
            .args(limits::start_arguments(
                &self.limits,
                &self.profile,
                &self.folder.join(STEPS),
            ))
            .current_dir(&self.folder)
            .env("TMPDIR", temporary)
            .env("ANIMA_WORK", &self.folder)
            .envs(self.environment.iter().map(|(name, value)| (*name, value)))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0);
        let mut shell = tokio::process::Command::from(shell);
        shell.kill_on_drop(true);
        shell
    }

    /// Runs the job until it ends, a limit ends it, or `stop` changes. Each line of its output
    /// goes to `lines`; a line is lost when the receiver is full, so that no reader can hold a
    /// limit back.
    pub async fn run(
        &mut self,
        context: &Context,
        stop: &mut watch::Receiver<bool>,
        lines: &mpsc::Sender<Told>,
    ) -> Ending {
        self.started = true;
        if clean::give(&self.folder, context.user).is_err() {
            return Ending::IsolationFailed;
        }
        let Ok(mut child) = self.command(context).spawn() else {
            return Ending::IsolationFailed;
        };
        let (sender, output) = mpsc::channel(256);
        let readers: Vec<JoinHandle<()>> = [
            child
                .stdout
                .take()
                .map(|out| tokio::spawn(output::forward(out, sender.clone()))),
            child
                .stderr
                .take()
                .map(|err| tokio::spawn(output::forward(err, sender.clone()))),
        ]
        .into_iter()
        .flatten()
        .collect();
        drop(sender);
        let mut process = Process {
            child,
            output,
            lines: lines.clone(),
        };
        let ending = self.watch(context, &mut process, stop).await;
        if !matches!(
            ending,
            Ending::Succeeded | Ending::StepFailed | Ending::ProgramMismatch
        ) {
            halt(context, &mut process.child).await;
        }
        readers.iter().for_each(JoinHandle::abort);
        ending
    }

    async fn watch(
        &self,
        context: &Context,
        process: &mut Process,
        stop: &mut watch::Receiver<bool>,
    ) -> Ending {
        let start = Instant::now();
        let deadline = start + Duration::from_secs(self.limits.seconds);
        let idle = start + Duration::from_secs(self.limits.idle_seconds);
        let mut measure = tokio::time::interval(MEASURE_EVERY);
        let mut working = !self.waits;
        loop {
            let turn = tokio::select! {
                status = process.child.wait() => Turn::Exited(status),
                Some(line) = process.output.recv() => Turn::Line(line),
                () = sleep_until(deadline) => Turn::End(Ending::LimitSeconds),
                () = sleep_until(idle), if !working => Turn::End(Ending::Idle),
                _ = measure.tick() => Turn::Measure,
                _ = stop.changed() => Turn::End(Ending::Stopped),
            };
            match turn {
                Turn::Exited(status) => return exit_ending(status),
                Turn::Line(line) => {
                    working = working || line.contains(RUNNER_JOB_STARTED);
                    let _ = process.lines.try_send(Told::Line { text: line });
                }
                Turn::End(ending) => return ending,
                Turn::Measure => {
                    if let Some(ending) = self.over_limit(context).await {
                        return ending;
                    }
                }
            }
        }
    }

    /// The limit of memory or disk that the job is over now, if any; a failed isolation when the
    /// rule of the firewall is no longer in force, as a different program can set `pf` off.
    async fn over_limit(&self, context: &Context) -> Option<Ending> {
        if !firewall::in_force().await {
            return Some(Ending::IsolationFailed);
        }
        let memory = limits::memory_bytes(context.user.uid).await;
        if memory.is_some_and(|bytes| bytes > self.limits.memory_bytes) {
            return Some(Ending::LimitMemory);
        }
        let mut folders = vec![self.folder.clone()];
        folders.extend(self.writable.iter().cloned());
        (limits::disk_bytes(folders).await > self.limits.disk_bytes).then_some(Ending::LimitDisk)
    }

    /// Ends each process of the build user, deletes the job folder and makes the home folder and
    /// the temporary folders empty, and says what each removal did (K10 Section 7).
    pub async fn clean(self, context: &Context) -> Cleaned {
        let isolation = if self.started {
            let mut gone = end_processes(context).await && clean::reset_home(context.user).await;
            for folder in self.writable.iter().skip(1) {
                gone &= clean::empty(folder, context.user).await;
            }
            deleted(gone && end_processes(context).await)
        } else {
            Deleted::None
        };
        let checkout = deleted(clean::remove(&self.folder).await);
        let secrets = if self.secrets.is_empty() {
            Deleted::None
        } else {
            checkout
        };
        Cleaned {
            isolation,
            checkout,
            secrets,
        }
    }
}

fn exit_ending(status: io::Result<ExitStatus>) -> Ending {
    match status.ok().and_then(|status| status.code()) {
        Some(0) => Ending::Succeeded,
        Some(EXIT_MISMATCH) => Ending::ProgramMismatch,
        Some(EXIT_LIMITS) => Ending::IsolationFailed,
        _ => Ending::StepFailed,
    }
}

const fn deleted(gone: bool) -> Deleted {
    if gone {
        Deleted::Deleted
    } else {
        Deleted::Failed
    }
}

/// Ends each process of the build user, and waits for the start shell.
async fn halt(context: &Context, child: &mut Child) {
    let _ = end_processes(context).await;
    if tokio::time::timeout(STOP_WAIT, child.wait()).await.is_err() {
        let _ = child.start_kill();
    }
}
