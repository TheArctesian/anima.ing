//! Boot recovery never starts a workspace or retries an uncertain build.
//!
//! Six units require this oneshot, so one record that does not read or reconcile must not stop
//! them all (OS3-R16). Such a record is left as it is and named in the journal; its reservation
//! is released only when the runtime proves it stopped, and the next boot tries it again.
use super::{Error, Result, builds, workspace};
use anima_os_maintenance::{
    Admission, recovery,
    reservations::{self, RuntimeOwner},
};
use std::{collections::BTreeSet, fs, os::unix::fs::OpenOptionsExt, path::Path, time::SystemTime};
use uuid::Uuid;

pub async fn run() -> Result<()> {
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(nix::libc::O_NOFOLLOW)
        .open("/run/anima-os/recovery.lock")?;
    lock.try_lock()
        .map_err(|_| Error::Refused("Node recovery is already running."))?;
    if recovery::ready()? {
        return Ok(());
    }
    let mut skipped = Skipped::default();
    match super::source_jobs::recover().await {
        Ok(failures) => {
            for (id, error) in failures {
                skipped.note("source job", Some(id), &error);
            }
        }
        Err(error) => skipped.note("source jobs", None, &error),
    }
    let running = reconcile_workspaces(&mut skipped, SystemTime::now()).await?;
    for id in identities(builds::store::ROOT, false, &mut skipped)? {
        if let Err(error) = builds::reconcile(id).await {
            skipped.note("build", Some(id), &error);
        }
    }
    let admission = Admission::cleanup()?;
    for reservation in reservations::list(&admission)? {
        if reservation.runtime == RuntimeOwner::Docker && running.contains(&reservation.run) {
            continue;
        }
        let released = match reservation.runtime {
            RuntimeOwner::Docker => {
                reservations::release_stopped(&admission, reservation.run, reservation.generation)
                    .await
            }
            RuntimeOwner::SystemdBuild => {
                reservations::release_build(&admission, reservation.run, reservation.generation)
                    .await
            }
        };
        if let Err(error) = released {
            skipped.note("reservation", Some(reservation.run), &error.into());
        }
    }
    recovery::complete(&admission)?;
    skipped.report();
    Ok(())
}

/// The records that recovery left for the next boot, each named once in the journal.
#[derive(Default)]
struct Skipped(usize);

impl Skipped {
    fn note(&mut self, what: &str, id: Option<Uuid>, error: &Error) {
        self.0 += 1;
        match id {
            Some(id) => eprintln!("anima-os-execution recover: skipped {what} {id}: {error}"),
            None => eprintln!("anima-os-execution recover: skipped {what}: {error}"),
        }
    }

    fn report(&self) {
        if self.0 > 0 {
            eprintln!(
                "anima-os-execution recover: completed with {} skipped record(s)",
                self.0
            );
        }
    }
}

async fn reconcile_workspaces(skipped: &mut Skipped, now: SystemTime) -> Result<BTreeSet<Uuid>> {
    let mut running = BTreeSet::new();
    for id in identities("/persist/anima-workspaces", true, skipped)? {
        match reconcile_workspace(id, now).await {
            Ok(Some(run)) => {
                running.insert(run);
            }
            Ok(None) => {}
            Err(error) => skipped.note("workspace", Some(id), &error),
        }
    }
    Ok(running)
}

/// The run of a workspace that is running again, or `None` when it has no running generation.
async fn reconcile_workspace(id: Uuid, now: SystemTime) -> Result<Option<Uuid>> {
    let state = workspace::record::required(id)?;
    match state.phase {
        workspace::record::Phase::Preparing | workspace::record::Phase::Prepared => Ok(None),
        // A tombstone is written after its removal completed; it is never replayed.
        workspace::record::Phase::Deleted => {
            workspace::record::purge_tombstone(id, now)?;
            Ok(None)
        }
        workspace::record::Phase::Deleting => {
            recover_workspace_removal(state).await?;
            Ok(None)
        }
        _ => {
            // A persisted stop intent must finish rather than turning back into running.
            let result = if state.phase == workspace::record::Phase::Stopping {
                workspace::stop(id, state.generation).await?
            } else {
                workspace::reconcile(id, state.generation).await?
            };
            if result["workspace"]["phase"] != "running" {
                return Ok(None);
            }
            state
                .run
                .map(Some)
                .ok_or(Error::Refused("Recovered workspace has no run identity."))
        }
    }
}

async fn recover_workspace_removal(state: workspace::record::Record) -> Result<()> {
    if let Some(binding) = state.handoff {
        workspace::cleanup::retire(agent_threads::managed::workspace::handoff::Source {
            workspace: state.workspace,
            generation: state.generation,
            principal: state
                .principal
                .ok_or(Error::Refused("The retained source has no owner."))?,
            binding,
        })
        .await?;
    } else {
        workspace::release(state.workspace, state.generation, true).await?;
    }
    Ok(())
}

fn identities(root: &str, files: bool, skipped: &mut Skipped) -> Result<Vec<Uuid>> {
    let mut ids = Vec::new();
    if !Path::new(root).try_exists()? {
        return Ok(ids);
    }
    for (count, entry) in fs::read_dir(root)?.enumerate() {
        if count >= 16384 {
            return Err(Error::Refused("Recovery inventory exceeded its bound."));
        }
        let path = entry?.path();
        if files && path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        if !files && path.file_name().is_some_and(|name| name == "locks") {
            continue;
        }
        let name = if files {
            path.file_stem()
        } else {
            path.file_name()
        };
        match name
            .and_then(|name| name.to_str())
            .and_then(|name| Uuid::parse_str(name).ok())
        {
            Some(id) => ids.push(id),
            None => skipped.note(
                "entry",
                None,
                &Error::Refused("Recovery inventory contains an invalid identity."),
            ),
        }
    }
    ids.sort();
    Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::{Skipped, identities};
    use uuid::Uuid;

    #[test]
    fn os3_r16_a_stray_record_name_is_skipped_and_the_others_recover() {
        let root = std::env::temp_dir().join(format!("anima-recovery-{}", std::process::id()));
        std::fs::create_dir_all(root.join("locks")).unwrap();
        let good = Uuid::from_u128(7);
        for name in [
            format!("{good}.json"),
            "not-a-uuid.json".into(),
            "x.pending".into(),
        ] {
            std::fs::write(root.join(name), b"{}").unwrap();
        }
        let mut skipped = Skipped::default();
        let found = identities(root.to_str().unwrap(), true, &mut skipped);
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(found.unwrap(), vec![good]);
        assert_eq!(skipped.0, 1, "only the stray record is skipped");
    }
}
