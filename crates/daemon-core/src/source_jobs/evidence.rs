//! Local cross-checks for a registered source job. These receipts come from
//! the workspace and artifact owners, never from a remote caller. Comparing
//! them grants no authority and supplies no independently signed source proof.
use crate::wire::{WorkJob, WorkKind, WorkType};
use serde_json::{Value, json};
use uuid::Uuid;

/// Return the observed commit only for a completed checkout of the requested source.
#[must_use]
pub fn checkout<'a>(job: &WorkJob, receipt: &'a Value) -> Option<&'a str> {
    if receipt["phase"] != "ready" {
        return None;
    }
    commit(job, &receipt["source"])
}

/// Compare the verified local result to the original job and its reserved
/// workspace, context and build. The local attempt UUID is distinct from the
/// Hub's numbered attempt. Source jobs always use workspace generation one.
#[must_use]
pub fn built<'a>(
    job: &WorkJob,
    (workspace, context, build): (Uuid, Uuid, Uuid),
    result: &'a Value,
) -> Option<&'a str> {
    if result["schema"] != 1
        || result["integrityVerified"] != true
        || result["workspace"] != json!(workspace)
        || result["generation"] != 1
        || result["context"] != json!(context)
        || result["attempt"] != json!(build)
    {
        return None;
    }
    commit(job, &result["source"])
}

fn commit<'a>(job: &WorkJob, source: &'a Value) -> Option<&'a str> {
    let requested = job.parameters["commit"].as_str()?;
    let observed = source["commit"].as_str()?;
    if job.work_type != WorkType::Build
        || job.kind != WorkKind::Container
        || job.parameters["recipe"] != "source_image_v1"
        || observed.len() != 40
        || observed.bytes().all(|b| b == b'0')
        || !observed
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        || !observed.eq_ignore_ascii_case(requested)
        || *source != json!({"repository":job.repository,"commit":observed})
    {
        return None;
    }
    Some(observed)
}
