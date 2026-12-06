//! One attempt of a job, from its folder to its clean-up: the container runs the fixed steps of the
//! type, in the lower limits of the hub and the machine; the program stops it at the first limit or
//! stop, and removes the container and the folder after each end (PRO-066).

use std::{process::ExitStatus, time::Duration};

use daemon_core::work::{
    container::{self, Container, JobLimits},
    socket::{Cleaned, Deleted, Ending, Job, Purpose, Steps, Told},
    steps::{self, EXIT_MISMATCH, RUNNER_JOB_STARTED},
};
use tokio::{
    process::Child,
    sync::{mpsc, watch},
    task::JoinHandle,
    time::{Instant, sleep_until},
};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::{Context, folder::Folder, output, unit::cgroup};

/// How often the program measures the folder of a job.
const DISK_EVERY: Duration = Duration::from_secs(10);

/// How long a stopped job may take before its runtime client is killed; the removal then kills
/// each process of the container.
const STOP_WAIT: Duration = Duration::from_secs(30);

/// The exit code of the runtime when it could not make the container.
const EXIT_RUNTIME: i32 = 125;

/// The longest time that the runtime may take to start the process of a container.
const PLACE_WAIT: Duration = Duration::from_mins(1);

/// How often the program asks the runtime for the process of a new container.
const PLACE_EVERY: Duration = Duration::from_millis(250);

/// How long a container whose cgroup is not of a job may take to end by itself, so that a job that
/// ended at once gets its own result.
const ENDED_WAIT: Duration = Duration::from_secs(1);

pub struct Attempt {
    id: Uuid,
    number: u32,
    folder: Folder,
    environment: Vec<(&'static str, String)>,
    limits: JobLimits,
    secrets: Vec<Purpose>,
    waits: bool,
    started: bool,
}

/// What one attempt runs: the script of its steps with their fixed variables, in its limits.
pub struct Plan<'a> {
    pub id: Uuid,
    pub attempt: u32,
    pub script: &'a str,
    pub environment: Vec<(&'static str, String)>,
    pub limits: JobLimits,
    pub secrets: Vec<Purpose>,
    /// A runner waits for GitHub to give it a job, and ends `idle` when none comes.
    pub waits: bool,
}

/// Makes the folder of a job with its steps; `None` when the steps do not hold or the folder
/// cannot be made, and the daemon refuses it with `no_isolation`.
#[must_use]
pub fn prepare(context: &Context, job: &Job) -> Option<Attempt> {
    let (script, environment) = steps::of(&job.steps, std::env::consts::ARCH)?;
    make(
        context,
        Plan {
            id: job.id,
            attempt: job.attempt,
            script,
            environment,
            limits: job.limits.within(&context.settings.limits),
            secrets: job.secrets.clone(),
            waits: matches!(job.steps, Steps::Runner { .. }),
        },
    )
}

/// Makes the folder of one attempt with the script of `plan`.
#[must_use]
pub fn make(context: &Context, plan: Plan<'_>) -> Option<Attempt> {
    let folder = Folder::make(&context.root, plan.id, plan.attempt, plan.script).ok()?;
    Some(Attempt {
        id: plan.id,
        number: plan.attempt,
        folder,
        environment: plan.environment,
        limits: plan.limits,
        secrets: plan.secrets,
        waits: plan.waits,
        started: false,
    })
}

/// The runtime client of a running container, the lines of its output, and where they go.
struct Process {
    child: Child,
    output: mpsc::Receiver<String>,
    lines: mpsc::Sender<Told>,
}

enum Turn {
    Exited(std::io::Result<ExitStatus>),
    Placed(bool),
    Line(String),
    End(Ending),
    Measure,
}

impl Attempt {
    #[must_use]
    pub fn needs(&self, purpose: Purpose) -> bool {
        self.secrets.contains(&purpose)
    }

    /// # Errors
    /// When the file of the secret cannot be written.
    pub fn secret(&self, purpose: Purpose, value: &Zeroizing<Vec<u8>>) -> std::io::Result<()> {
        self.folder.secret(purpose, value)
    }

    /// The job folder of the attempt on the computer.
    #[must_use]
    pub fn folder(&self) -> &std::path::Path {
        self.folder.path()
    }

    fn name(&self) -> String {
        container::name(self.id, self.number)
    }

    /// Runs the container until it ends, a limit ends it, or `stop` changes. Each line of its
    /// output goes to `lines`; a line is lost when the receiver is full, so that no reader can
    /// hold a limit back.
    pub async fn run(
        &mut self,
        context: &Context,
        stop: &mut watch::Receiver<bool>,
        lines: &mpsc::Sender<Told>,
    ) -> Ending {
        let arguments = container::arguments(&Container {
            id: self.id,
            attempt: self.number,
            image: &context.settings.image,
            folder: self.folder.path(),
            limits: &self.limits,
            processors: processors(),
            environment: &self.environment,
        });
        self.started = true;
        let Ok(mut child) = context.podman.spawn(&arguments) else {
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
            halt(context, &self.name(), &mut process.child).await;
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
        let mut measure = tokio::time::interval(DISK_EVERY);
        let mut working = !self.waits;
        let name = self.name();
        let placement = placed(context, &name);
        tokio::pin!(placement);
        let mut checked = false;
        loop {
            let turn = tokio::select! {
                status = process.child.wait() => Turn::Exited(status),
                held = &mut placement, if !checked => Turn::Placed(held),
                Some(line) = process.output.recv() => Turn::Line(line),
                () = sleep_until(deadline) => Turn::End(Ending::LimitSeconds),
                () = sleep_until(idle), if !working => Turn::End(Ending::Idle),
                _ = measure.tick() => Turn::Measure,
                _ = stop.changed() => Turn::End(Ending::Stopped),
            };
            match turn {
                Turn::Exited(status) => return self.exit_ending(context, status).await,
                Turn::Placed(held) => {
                    checked = true;
                    if !held {
                        return self.unplaced(context, process).await;
                    }
                }
                Turn::Line(line) => {
                    working = working || line.contains(RUNNER_JOB_STARTED);
                    let _ = process.lines.try_send(Told::Line { text: line });
                }
                Turn::End(ending) => return ending,
                Turn::Measure => {
                    if self.folder.bytes().await > self.limits.disk_bytes {
                        return Ending::LimitDisk;
                    }
                }
            }
        }
    }

    async fn exit_ending(&self, context: &Context, status: std::io::Result<ExitStatus>) -> Ending {
        let code = status.ok().and_then(|status| status.code());
        match code {
            Some(0) => Ending::Succeeded,
            Some(EXIT_MISMATCH) => Ending::ProgramMismatch,
            _ if context.podman.killed_for_memory(&self.name()).await => Ending::LimitMemory,
            Some(EXIT_RUNTIME) | None => Ending::IsolationFailed,
            Some(_) => Ending::StepFailed,
        }
    }

    /// The end of a container whose cgroup is not of a job, or has no limit: `isolation_failed`,
    /// unless it already ended by itself.
    async fn unplaced(&self, context: &Context, process: &mut Process) -> Ending {
        match tokio::time::timeout(ENDED_WAIT, process.child.wait()).await {
            Ok(status) => self.exit_ending(context, status).await,
            Err(_) => Ending::IsolationFailed,
        }
    }

    /// Removes the container and the folder, and says what each removal did (K10 Section 7).
    pub async fn clean(self, context: &Context) -> Cleaned {
        let name = self.name();
        let isolation = if self.started {
            deleted(context.podman.remove(&name).await)
        } else {
            Deleted::None
        };
        let checkout = deleted(context.podman.remove_folder(self.folder.path()).await);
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

/// Whether the process of the container runs in a cgroup of a job of the unit with each limit
/// (SF-NEW-jobscgroup). It waits while the runtime starts the container; false when no process
/// comes in [`PLACE_WAIT`].
async fn placed(context: &Context, name: &str) -> bool {
    let until = Instant::now() + PLACE_WAIT;
    while Instant::now() < until {
        if let Some(pid) = context.podman.pid(name).await.filter(|pid| *pid != 0) {
            return cgroup::limits_hold(&context.cgroup, pid);
        }
        tokio::time::sleep(PLACE_EVERY).await;
    }
    false
}

/// Each processor of the computer but one, so that a job leaves room for the daemon and the person.
fn processors() -> u32 {
    std::thread::available_parallelism()
        .map_or(1, |count| u32::try_from(count.get()).unwrap_or(u32::MAX))
        .saturating_sub(1)
        .max(1)
}

const fn deleted(gone: bool) -> Deleted {
    if gone {
        Deleted::Deleted
    } else {
        Deleted::Failed
    }
}

/// Stops the container through its init process, and waits for the runtime client.
async fn halt(context: &Context, name: &str, child: &mut Child) {
    let _ = context.podman.stop(name).await;
    if tokio::time::timeout(STOP_WAIT, child.wait()).await.is_err() {
        let _ = child.start_kill();
    }
}
