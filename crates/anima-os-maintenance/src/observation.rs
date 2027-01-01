use crate::{
    Error, drain, hosting, reconcile, reservations, restart_locks, source_capture, source_pipeline,
    update_window,
    workloads::{self, Strategy, Workload},
};
use serde::{Deserialize, Serialize};
use std::{fs, io, time::SystemTime};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Impact {
    drain: Option<drain::Drain>,
    update_window_ends_at: Option<u64>,
    reservations: Option<usize>,
    source_in_progress: Option<bool>,
    running_docker: Option<usize>,
    legacy_running: Option<bool>,
    /// The work that holds a restart now, as "waiting on <job>" names it (AOS-046).
    waiting_on: Option<Vec<String>>,
    hosting_clear: bool,
    pending_transition: bool,
    ready: bool,
}

/// Observe maintenance blockers without holding admission across the engine query.
///
/// # Errors
/// The current drain or power-transition record could not be read.
pub async fn impact() -> Result<Impact, Error> {
    let observed = observe().await.ok();
    let running_docker = observed.as_ref().map(|observed| observed.workloads.len());
    let waiting_on = observed.map(|observed| observed.holds);
    let legacy_running = podman_running().ok();
    let reservations = reservations::count().ok();
    let source_in_progress = source_work().ok();
    let hosting_clear = hosting::available().is_ok();
    let pending_transition = !reconcile::status()?.is_null();
    Ok(Impact {
        drain: drain::status()?,
        update_window_ends_at: update_window::active_until(SystemTime::now())?,
        ready: waiting_on.as_ref().is_some_and(Vec::is_empty)
            && hosting_clear
            && !pending_transition,
        reservations,
        source_in_progress,
        running_docker,
        legacy_running,
        waiting_on,
        hosting_clear,
        pending_transition,
    })
}

fn source_work() -> Result<bool, Error> {
    Ok(source_pipeline::active()?.is_some() || source_capture::active()?)
}

/// The running work of the node: each name that holds a restart, and the containers with their
/// strategy. Work that cannot be observed is an error, never an empty list.
pub(super) struct Observed {
    pub(super) holds: Vec<String>,
    pub(super) workloads: Vec<Workload>,
}

pub(super) async fn observe() -> Result<Observed, Error> {
    let mut holds = restart_locks::held()?;
    holds.extend(reservations::named()?);
    if source_pipeline::active()?.is_some() {
        holds.push("source build".into());
    }
    if source_capture::active()? {
        holds.push("source capture".into());
    }
    // Without writes the rebuild has stopped, and its record cannot say so.
    if drive_job().is_some_and(|job| job.holds_restart()) && !crate::system_refuses_writes() {
        holds.push("drive replacement".into());
    }
    let workloads = workloads::running().await?;
    holds.extend(
        workloads
            .iter()
            .filter(|workload| workload.strategy == Strategy::Hold)
            .map(Workload::job),
    );
    if podman_running()? {
        holds.push("legacy Podman workloads".into());
    }
    Ok(Observed { holds, workloads })
}

const DRIVE_JOB: &str = "/persist/anima-drives/operation.json";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DriveJob {
    kind: String,
    phase: String,
    ended_at: Option<String>,
}

impl DriveJob {
    /// A job that failed has ended too, until a person starts it again.
    fn runs(&self) -> bool {
        self.ended_at.is_none()
    }

    /// The job changes the boot files or needs the systems that it began with.
    fn holds_systems(&self) -> bool {
        self.runs() && matches!(self.kind.as_str(), "protect" | "replace")
    }

    /// A restart makes the rebuild begin again at zero. Other steps hold the maintenance lock or
    /// go on after a restart (OS3-R42).
    fn holds_restart(&self) -> bool {
        self.runs() && self.kind == "replace" && self.phase == "joining"
    }
}

/// A record that cannot be read holds nothing: the files are safe without the hold.
fn drive_job() -> Option<DriveJob> {
    crate::read_receipt(DRIVE_JOB, 64 * 1024).ok().flatten()
}

/// Whether no system may be staged or removed now, because a system drive is being added.
#[must_use]
pub fn drive_job_holds_systems() -> bool {
    drive_job().is_some_and(|job| job.holds_systems())
}

/// One line for "waiting on <job>": the first few names and the count of the others.
pub(super) fn summary(holds: &[String]) -> String {
    const SHOWN: usize = 4;
    let shown = holds
        .iter()
        .take(SHOWN)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    match holds.len().saturating_sub(SHOWN) {
        0 => shown,
        more => format!("{shown} and {more} more"),
    }
}

fn podman_running() -> Result<bool, Error> {
    // Rootless Podman workloads are not visible to the system Docker engine.
    for entry in fs::read_dir("/proc")? {
        let entry = entry?;
        if !entry
            .file_name()
            .as_encoded_bytes()
            .iter()
            .all(u8::is_ascii_digit)
        {
            continue;
        }
        match fs::read_to_string(entry.path().join("comm")) {
            Ok(name) if name.trim() == "conmon" => return Ok(true),
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::DriveJob;
    use serde_json::json;

    fn job(kind: &str, phase: &str, ended: Option<&str>) -> DriveJob {
        serde_json::from_value(
            json!({"kind": kind, "phase": phase, "endedAt": ended, "error": null}),
        )
        .expect("a job record")
    }

    #[test]
    fn a_drive_that_is_added_holds_systems_until_the_job_ends() {
        assert!(job("protect", "balancing", None).holds_systems());
        assert!(job("replace", "copying-boot", None).holds_systems());
        assert!(!job("replace", "done", Some("2027-01-01T00:00:00Z")).holds_systems());
        assert!(!job("check", "checking", None).holds_systems());
    }

    #[test]
    fn only_a_rebuild_that_runs_holds_a_restart() {
        assert!(job("replace", "joining", None).holds_restart());
        assert!(!job("replace", "joining", Some("2027-01-01T00:00:00Z")).holds_restart());
        assert!(!job("replace", "balancing", None).holds_restart());
        assert!(!job("protect", "joining", None).holds_restart());
    }
}
