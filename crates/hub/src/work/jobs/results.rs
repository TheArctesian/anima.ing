//! The result of an attempt as the hub keeps it (K10 Section 7): fixed codes and numbers, never text from the job or the machine.
//! A machine, or a person with its daemon token, could otherwise put text of its choice where a screen or an MCP tool shows it.

use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::files::MAX_FILES;
use daemon_core::model_work::found::{MAX_FOUND, Tool, is_shown_name};
use daemon_core::model_work::memory::keep::IDLE_SECONDS;
use daemon_core::model_work::names::{Word as _, is_lower_hex};
use daemon_core::wire::{
    Cleanup, CopyOutcome, FoundEntry, Freed, LoadEntry, ModelOutcome, ModelState, Removed,
    ServerLoads, WorkKind, WorkResult, WorkState, WorkType,
};

/// The outcomes of K10 Section 7.
const OUTCOMES: [&str; 5] = ["succeeded", "failed", "idle", "stopped", "refused"];

/// The causes of K10 Section 5 (a refusal) and of Section 7 (an end).
const CAUSES: [&str; 18] = [
    "type_unknown",
    "kind_not_permitted",
    "member_unknown",
    "secret_unknown",
    "switch_off",
    "policy",
    "no_isolation",
    "unclean",
    "repository_not_permitted",
    "runner_too_old",
    "step_failed",
    "limit_seconds",
    "limit_memory",
    "limit_disk",
    "program_mismatch",
    "secret_failed",
    "isolation_failed",
    "orphan",
];

/// What the hub stores for a cause that it does not know (K10 Section 7).
pub(super) const UNKNOWN_CAUSE: &str = "failed";

const CLEANED: [&str; 3] = ["deleted", "failed", "none"];

/// The states of a copy (K11 Section 11).
const COPY_STATES: [&str; 5] = [
    "downloading",
    "downloaded",
    "validating",
    "validated",
    "failed",
];

/// The result with only codes of the fixed lists: a cause that the hub does not know becomes
/// `failed`. A model item also has the causes of K11 Section 5 and the member `model`; each
/// other kind has no `model`. `None` when the outcome, a member of `cleanup` or the state of
/// the copy is not of its list: the report is `MALFORMED`.
pub(super) fn checked(result: &WorkResult, kind: WorkKind) -> Option<WorkResult> {
    let Cleanup {
        isolation,
        checkout,
        secrets,
        keychain,
    } = &result.cleanup;
    let cleaned = [isolation, checkout, secrets, keychain]
        .iter()
        .all(|member| CLEANED.contains(&member.as_str()));
    let model = kind == WorkKind::Model;
    if result.admission.is_some() {
        return None;
    }
    let outcome = match &result.model {
        None => None,
        Some(_) if !model => return None,
        Some(ModelOutcome::Copy(copy)) => Some(ModelOutcome::Copy(checked_copy(copy)?)),
        Some(ModelOutcome::State(state)) => Some(ModelOutcome::State(checked_state(state)?)),
    };
    if !cleaned || !OUTCOMES.contains(&result.outcome.as_str()) {
        return None;
    }
    let cause = result.cause.as_deref().map(|cause| {
        if CAUSES.contains(&cause) || (model && Cause::is_code(cause)) {
            cause.to_owned()
        } else {
            UNKNOWN_CAUSE.to_owned()
        }
    });
    Some(WorkResult {
        cause,
        model: outcome,
        health: None,
        removed: None,
        data_not_restored: None,
        admission: None,
        ..result.clone()
    })
}

const HOST_CAUSES: &[&str] = &[
    "applications_off",
    "file_not_permitted",
    "not_adopted",
    "not_at_machine",
    "busy",
    "nothing_kept",
    "no_digest",
    "name_taken",
    "migration_held",
    "protected",
    "start_not_permitted",
    "no_container",
    // An `application_apply` that a cancel ended with no change (K10 Section 6.4.6, HOST-070).
    "cancelled",
];

const OVERRIDE_CAUSES: &[&str] = &[
    "unsupported_machine",
    "stale_report",
    "check_expired",
    "policy_changed",
    "management_disabled",
    "network_grant_required",
    "host_port_in_use",
    "project_exists",
    "capacity",
    "inventory_incomplete",
    "probe_failed",
    "file_mismatch",
    "engine_start_refused",
    "apply_failed",
    "outcome_unconfirmed",
];

/// A reason safe for the scoped application history projection.
pub(super) fn public_host_cause(cause: &str) -> bool {
    CAUSES.contains(&cause) || HOST_CAUSES.contains(&cause)
}

pub(super) fn host(result: &WorkResult, state: WorkState, kind: WorkType) -> Option<WorkResult> {
    let wanted = match state {
        WorkState::Done => "succeeded",
        WorkState::Failed => "failed",
        WorkState::Stopped => "stopped",
        WorkState::Refused => "refused",
        _ => return None,
    };
    let Cleanup {
        isolation,
        checkout,
        secrets,
        keychain,
    } = &result.cleanup;
    if result.outcome != wanted
        || result.seconds > 1 << 53
        || [isolation, checkout, secrets, keychain]
            .iter()
            .any(|member| member.as_str() != "none")
    {
        return None;
    }
    let admits_proof = kind == WorkType::ApplicationAdmission && state == WorkState::Done;
    if result.admission.is_some() != admits_proof {
        return None;
    }
    let apply = matches!(
        kind,
        WorkType::ApplicationApply
            | WorkType::ApplicationBack
            | WorkType::AdoptedApply
            | WorkType::CatalogueOverrideApply
    );
    let health = if apply { result.health } else { None };
    if apply && state == WorkState::Done && health.is_none() {
        return None;
    }
    let removed = if matches!(kind, WorkType::ApplicationRemove | WorkType::DockerPrune)
        && state == WorkState::Done
    {
        result.removed.map(checked_removed)
    } else {
        None
    };
    let data_not_restored = if kind == WorkType::ApplicationBack && state == WorkState::Done {
        Some(result.data_not_restored?)
    } else {
        None
    };
    Some(WorkResult {
        cause: host_cause(result, kind),
        health,
        model: None,
        removed,
        data_not_restored,
        admission: result.admission.clone(),
        ..result.clone()
    })
}

fn host_cause(result: &WorkResult, kind: WorkType) -> Option<String> {
    result.cause.as_deref().map(|cause| {
        if public_host_cause(cause)
            || (kind.is_catalogue_override() && OVERRIDE_CAUSES.contains(&cause))
        {
            cause.to_owned()
        } else {
            "unknown".to_owned()
        }
    })
}

/// Use the queued removal choice when accepting a signed result or its retry.
pub(super) fn for_host_job(
    result: &WorkResult,
    state: WorkState,
    job: &super::model::Job,
) -> Option<WorkResult> {
    let mut checked = host(result, state, job.asked.work_type)?;
    mask_unrequested_removal_volumes(job, &mut checked);
    Some(checked)
}

/// Discard a volume result when the queued removal kept its data.
pub(super) fn mask_unrequested_removal_volumes(job: &super::model::Job, result: &mut WorkResult) {
    if job.asked.work_type == WorkType::ApplicationRemove
        && job.asked.parameters["volumes"].as_bool() != Some(true)
        && let Some(removed) = &mut result.removed
    {
        removed.volumes = None;
    }
}

/// A count or a size above the integers that a JSON number holds exactly is not a fact.
fn checked_removed(removed: Removed) -> Removed {
    let fit = |freed: Freed| Freed {
        count: freed.count.min(1 << 53),
        bytes: freed.bytes.min(1 << 53),
    };
    Removed {
        containers: fit(removed.containers),
        networks: fit(removed.networks),
        volumes: removed.volumes.map(fit),
        images: removed.images.map(fit),
    }
}

/// A copy outcome of a state of K11 Section 11, with at most one hash for each file.
fn checked_copy(copy: &CopyOutcome) -> Option<CopyOutcome> {
    let hashes_fit = copy.file_hashes.len() <= MAX_FILES
        && copy
            .file_hashes
            .iter()
            .all(|hash| is_lower_hex(&hash.sha256, 64));
    (COPY_STATES.contains(&copy.copy_state.as_str()) && hashes_fit).then(|| copy.clone())
}

/// The states of a copy in the memory of a server (K11 Section 11.1).
const LOAD_STATES: [&str; 4] = ["loading", "ready", "active", "unloading"];

/// The most servers of a node, and the most copies of a server, that the hub keeps (K11 Section 11.1).
const MAX_SERVERS: usize = 16;
const MAX_LOADS: usize = 16;

/// The found models and the loads of a state that keep the rules of K11 Sections 8 and 11.1: the
/// others are left out, so a machine cannot put text of its choice where the screen shows them.
/// `None` when the time is not RFC 3339.
fn checked_state(state: &ModelState) -> Option<ModelState> {
    let at = chrono::DateTime::parse_from_rfc3339(&state.at).ok()?;
    let found = state
        .found
        .iter()
        .filter(|entry| found_fits(entry))
        .take(MAX_FOUND)
        .cloned()
        .collect();
    let servers = state
        .servers
        .iter()
        .take(MAX_SERVERS)
        .map(|server| ServerLoads {
            server: server.server,
            models: server
                .models
                .iter()
                .filter(|entry| load_fits(entry))
                .take(MAX_LOADS)
                .cloned()
                .collect(),
        })
        .collect();
    Some(ModelState {
        at: state.at.clone(),
        bandwidth: state
            .bandwidth
            .filter(|sample| sample.fresh(at.timestamp())),
        found,
        servers,
    })
}

fn load_fits(entry: &LoadEntry) -> bool {
    LOAD_STATES.contains(&entry.state.as_str()) && IDLE_SECONDS.contains(&entry.idle_seconds)
}

fn found_fits(entry: &FoundEntry) -> bool {
    let format_fits = match entry.format.as_str() {
        "gguf" => true,
        "safetensors" => !entry.usable,
        _ => false,
    };
    is_lower_hex(&entry.found, 64)
        && Tool::parse(&entry.tool).is_some()
        && is_shown_name(&entry.name)
        && format_fits
        && (1..=u32::try_from(MAX_FILES).unwrap_or(u32::MAX)).contains(&entry.files)
}
