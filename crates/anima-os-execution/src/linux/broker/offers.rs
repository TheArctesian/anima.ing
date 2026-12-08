//! The offers poll: one `docker ps` for all workspaces, and a full probe of a running
//! generation only when its last proof is older than [`recent::FRESH_FOR`] (OS3-R16).
use super::recent::{Generation, Proof, Recent};
use crate::linux::{Error, Result, command, workspace};
use agent_threads::managed::{
    Offer,
    servers::{Inventory, Listeners},
};
use std::{
    collections::BTreeSet,
    sync::{Arc, Mutex, PoisonError},
    time::{Duration, Instant},
};
use tokio::{sync::Semaphore, task::JoinSet};
use uuid::Uuid;

pub(super) async fn offers(detect_servers: bool, recent: &Mutex<Recent>) -> Result<Inventory> {
    let (mut offers, candidates) = listed()?;
    let running = if candidates.is_empty() {
        BTreeSet::new()
    } else {
        running_generations().await
    };
    let now = Instant::now();
    let mut proofs = Vec::new();
    let mut probes = JoinSet::new();
    let slots = Arc::new(Semaphore::new(8));
    for (index, generation) in candidates {
        if !running.contains(&generation) {
            continue;
        }
        let cached = held(recent).fresh(generation, now);
        if let Some(proof) = cached {
            proofs.push((index, generation, proof));
        } else {
            let slots = Arc::clone(&slots);
            probes.spawn(async move {
                let _slot = slots.acquire_owned().await;
                (index, generation, probe(generation).await)
            });
        }
    }
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while let Ok(Some(result)) = tokio::time::timeout_at(deadline, probes.join_next()).await {
        if let Ok((index, generation, Some(proof))) = result {
            held(recent).prove(generation, proof.clone(), Instant::now());
            proofs.push((index, generation, proof));
        }
    }
    probes.abort_all();
    held(recent).keep_only(
        &proofs
            .iter()
            .map(|(_, generation, _)| *generation)
            .collect(),
    );
    let mut servers = Vec::new();
    for (index, (workspace, generation), proof) in proofs {
        offers[index].ready = true;
        if detect_servers && !proof.ports.is_empty() {
            servers.push(Listeners {
                workspace,
                generation,
                ports: proof.ports,
            });
        }
    }
    Ok(Inventory {
        workspaces: offers,
        servers,
    })
}

/// The offers, none ready yet, and the index of each running generation that may be probed.
type Listed = (Vec<Offer>, Vec<(usize, Generation)>);

fn listed() -> Result<Listed> {
    let inventory = workspace::inventory()?;
    let entries = inventory["entries"]
        .as_array()
        .ok_or(Error::Refused("Workspace inventory unavailable."))?;
    if inventory["truncated"] != false || entries.len() > 128 {
        return Err(Error::Refused(
            "Workspace offer inventory exceeded its limit.",
        ));
    }
    let admission_ready = anima_os_maintenance::recovery::ready().unwrap_or(false);
    let mut offers = Vec::new();
    let mut candidates = Vec::new();
    for entry in entries {
        let workspace = serde_json::from_value(entry["workspace"].clone())?;
        let generation = entry["generation"]
            .as_u64()
            .ok_or(Error::Refused("Invalid workspace generation."))?;
        if generation == 0 {
            continue;
        }
        if admission_ready && entry["phase"] == "running" {
            candidates.push((offers.len(), (workspace, generation)));
        }
        offers.push(Offer {
            workspace,
            generation,
            ready: false,
        });
    }
    Ok((offers, candidates))
}

fn held(recent: &Mutex<Recent>) -> std::sync::MutexGuard<'_, Recent> {
    recent.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The runner answers and the preview listeners are read; `None` when either fails in time.
async fn probe((workspace, generation): Generation) -> Option<Proof> {
    let container = tokio::time::timeout(
        Duration::from_secs(2),
        workspace::readiness(workspace, generation),
    )
    .await
    .ok()?
    .ok()?;
    let ports = workspace::servers::observe(vec![(workspace, generation, container.clone())])
        .await
        .into_iter()
        .next()
        .map_or_else(Vec::new, |listeners| listeners.ports);
    Some(Proof { container, ports })
}

/// Each running workspace container, by its labels; empty when Docker does not answer.
async fn running_generations() -> BTreeSet<Generation> {
    command::docker(&[
        "ps",
        "--filter",
        "label=ing.anima.workspace",
        "--format",
        r#"{{.Label "ing.anima.workspace"}} {{.Label "ing.anima.generation"}}"#,
    ])
    .await
    .map_or_else(|_| BTreeSet::new(), |text| running(&text))
}

fn running(text: &str) -> BTreeSet<Generation> {
    text.lines()
        .filter_map(|line| {
            let (workspace, generation) = line.trim().split_once(' ')?;
            Some((Uuid::parse_str(workspace).ok()?, generation.parse().ok()?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::running;
    use uuid::Uuid;

    #[test]
    fn os3_r16_one_listing_names_every_running_generation() {
        let workspace = Uuid::from_u128(1);
        let text = format!(
            "{workspace} 4\n{} 2\nnot-a-workspace 1\n{workspace} x\n\n",
            Uuid::from_u128(2)
        );
        assert_eq!(
            running(&text),
            [(workspace, 4), (Uuid::from_u128(2), 2)]
                .into_iter()
                .collect()
        );
    }
}
