//! LM Studio v1 owns its download jobs. Dropping this future stops polling.
use super::super::{STUDIO, builtin_target, query, studio::rows};
use super::{Action, Failure, component};
use serde_json::{Value, json};
use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn request(path: &str, body: Option<Value>) -> Result<Value, Failure> {
    query(STUDIO, path, body)
        .await
        .filter(|reply| reply["error"].is_null())
        .ok_or(Failure::Studio)
}

fn catalog(name: &str) -> bool {
    name.len() <= 128
        && name.split_once('/').is_some_and(|(publisher, slug)| {
            !publisher.contains('.') && component(publisher) && component(slug)
        })
}

fn pending(reply: &Value, expected: Option<&str>) -> Result<Option<String>, Failure> {
    if expected.is_none() && reply["status"] == "already_downloaded" {
        return Ok(None);
    }
    let job = reply["job_id"]
        .as_str()
        .filter(|id| id.len() <= 128 && component(id) && expected.is_none_or(|old| old == *id))
        .ok_or(Failure::Studio)?;
    match reply["status"].as_str() {
        Some("downloading") => Ok(Some(job.to_owned())),
        Some("completed") => Ok(None),
        Some("paused") => Err(Failure::Paused),
        _ => Err(Failure::Studio),
    }
}

fn percent(reply: &Value) -> Option<u64> {
    let bytes = reply["downloaded_bytes"].as_u64()?;
    let total = reply["total_size_bytes"].as_u64()?;
    if bytes > total {
        return None;
    }
    bytes.checked_mul(100)?.checked_div(total)
}

async fn download(name: &str, mut progress: impl FnMut(u64) -> bool) -> Result<(), Failure> {
    if !catalog(name) {
        return Err(Failure::Catalog);
    }
    let mut reply = request("/api/v1/models/download", Some(json!({"model":name}))).await?;
    let mut job = pending(&reply, None)?;
    let mut previous = None;
    while let Some(id) = job {
        if let Some(value) = percent(&reply)
            && previous != Some(value)
        {
            if !progress(value) {
                return Err(Failure::Studio);
            }
            previous = Some(value);
        }
        sleep(Duration::from_secs(1)).await;
        let path = format!("/api/v1/models/download/status/{id}");
        reply = timeout(Duration::from_secs(30), request(&path, None))
            .await
            .map_err(|_| Failure::Studio)??;
        job = pending(&reply, Some(&id))?;
    }
    Ok(())
}

fn installed(list: &Value, name: &str, loaded: bool) -> bool {
    let id = format!("@lmstudio/{name}");
    builtin_target(&id).is_some()
        && list["models"].as_array().is_some_and(|models| {
            models
                .iter()
                .flat_map(rows)
                .any(|row| row["id"] == id && row["loaded"] == loaded)
        })
}

async fn residency(name: &str, unload: bool) -> Result<(), Failure> {
    let list = request("/api/v1/models", None).await?;
    if !installed(&list, name, unload) {
        return Err(Failure::Residency);
    }
    let (path, body) = if unload {
        ("/api/v1/models/unload", json!({"instance_id":name}))
    } else {
        ("/api/v1/models/load", json!({"model":name}))
    };
    let reply = request(path, Some(body)).await?;
    let instance = reply["instance_id"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or(Failure::Studio)?;
    if (unload && instance != name) || (!unload && reply["type"] != "llm") {
        return Err(Failure::Studio);
    }
    Ok(())
}

/// Apply a reviewed change using the built-in LM Studio peer.
///
/// # Errors
/// Reject unconfirmed actions, invalid catalog IDs, stale model states and failed jobs.
pub async fn run(
    name: &str,
    action: Action,
    confirmed: bool,
    progress: impl FnMut(u64) -> bool,
) -> Result<(), Failure> {
    if !confirmed {
        return Err(Failure::Confirmation);
    }
    if action == Action::Delete {
        return Err(Failure::Unsupported);
    }
    if action == Action::Download {
        timeout(Duration::from_hours(6), download(name, progress)).await
    } else {
        timeout(
            Duration::from_mins(5),
            residency(name, action == Action::Unload),
        )
        .await
    }
    .map_err(|_| Failure::Studio)?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn requires_consent_and_only_accepts_catalog_ids() {
        for action in [Action::Download, Action::Load, Action::Unload] {
            assert!(matches!(
                run("ibm/granite-4-micro", action, false, |_| true).await,
                Err(Failure::Confirmation)
            ));
        }
        assert!(matches!(
            run("ibm/granite-4-micro", Action::Delete, true, |_| true).await,
            Err(Failure::Unsupported)
        ));
        assert!(catalog("ibm/granite-4-micro"));
        for bad in [
            "https://host/a",
            "host.tld/a",
            "../a",
            "p/a/b",
            "a",
            "a/b?c",
            "a/b\n",
        ] {
            assert!(!catalog(bad));
        }
    }

    #[test]
    fn tracks_only_the_original_job_until_completion() {
        let mut reply = json!({"status":"downloading","job_id":"job_123","downloaded_bytes":3,"total_size_bytes":8});
        assert_eq!(pending(&reply, None).unwrap().as_deref(), Some("job_123"));
        assert_eq!(percent(&reply), Some(37));
        reply["total_size_bytes"] = json!(0);
        assert_eq!(percent(&reply), None);
        reply["status"] = json!("completed");
        assert!(pending(&reply, Some("other")).is_err());
        assert_eq!(pending(&reply, Some("job_123")).unwrap(), None);
        for status in ["failed", "paused", "unknown", "already_downloaded"] {
            reply["status"] = json!(status);
            assert!(pending(&reply, Some("job_123")).is_err());
        }
        assert_eq!(
            pending(&json!({"status":"already_downloaded"}), None).unwrap(),
            None
        );
        assert!(pending(&json!({"status":"downloading","job_id":"../a"}), None).is_err());
    }

    #[test]
    fn loads_by_key_and_unloads_only_local_instances() {
        let list = json!({"models":[
            {"type":"llm","key":"a/b","loaded_instances":[]},
            {"type":"llm","key":"other","loaded_instances":[{"id":"alias"},{"id":"away","remote":true}]},
            {"type":"llm","key":"remote","remote":true,"loaded_instances":[]}
        ]});
        assert!(installed(&list, "a/b", false));
        assert!(!installed(&list, "a/b", true));
        assert!(!installed(&list, "other", true));
        assert!(installed(&list, "alias", true));
        assert!(!installed(&list, "away", true));
        assert!(!installed(&list, "remote", false));
    }
}
