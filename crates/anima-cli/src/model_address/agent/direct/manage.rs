//! Changes are limited to built-in peers.
pub mod studio;
use super::{OLLAMA, connected, identity};
use futures_util::TryStreamExt as _;
use http_body_util::BodyExt as _;
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;
use tokio::io::{AsyncBufRead, AsyncBufReadExt as _, AsyncReadExt as _};
use tokio_util::io::StreamReader;

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Download,
    Load,
    Unload,
    Delete,
}

#[derive(Debug, thiserror::Error)]
pub enum Failure {
    #[error("Enter an LM Studio catalog ID, such as ibm/granite-4-micro.")]
    Catalog,
    #[error(
        "Check LM Studio’s local v1 server, storage and model status. A download may still be running."
    )]
    Studio,
    #[error("The download is paused. Resume it in LM Studio.")]
    Paused,
    #[error("Refresh Local and check whether the LM Studio model is loaded.")]
    Residency,
    #[error("Enter a local Ollama library name, such as llama3.2:3b.")]
    Name,
    #[error("Confirm the model change first.")]
    Confirmation,
    #[error("Start Ollama on this computer and check the model name and available storage.")]
    Runtime,
    #[error("Refresh Local and choose an installed Ollama model.")]
    Missing,
    #[error("Ollama did not finish. Check the model, available memory and disk space.")]
    Incomplete,
    #[error("Only installed local Ollama tags can be deleted.")]
    Unsupported,
    #[error("Could not verify deletion. Refresh Local and check the Ollama tag.")]
    Deletion,
}

fn component(s: &str) -> bool {
    s.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        && !s.contains("..")
        && !s.ends_with('.')
}

fn valid(name: &str) -> bool {
    if name.len() > 128 || name.to_ascii_lowercase().contains("cloud") {
        return false;
    }
    let model = match name.split_once(':') {
        Some((model, suffix)) if component(suffix) => model,
        Some(_) => return false,
        None => name,
    };
    match model.split_once('/') {
        Some((publisher, slug)) => {
            !publisher.contains('.') && component(publisher) && component(slug)
        }
        None => component(model),
    }
}

fn payload(name: &str, action: Action, confirmed: bool) -> Result<(&'static str, Value), Failure> {
    if !valid(name) {
        return Err(Failure::Name);
    }
    match action {
        Action::Download | Action::Delete if !confirmed => Err(Failure::Confirmation),
        Action::Delete => Ok(("/api/delete", json!({"model":name}))),
        Action::Download => Ok(("/api/pull", json!({"model":name,"stream":true}))),
        Action::Load => Ok((
            "/api/generate",
            json!({"model":name,"stream":false,"keep_alive":"5m"}),
        )),
        Action::Unload => Ok((
            "/api/generate",
            json!({"model":name,"stream":false,"keep_alive":0}),
        )),
    }
}

fn absent(tags: &Value, name: &str) -> bool {
    tags["models"].as_array().is_some_and(|models| {
        models.iter().all(|model| {
            model["model"]
                .as_str()
                .is_some_and(|tag| !tag.is_empty() && tag != name)
        })
    })
}

/// Download from the Ollama library, remove a local tag or change residency.
/// Progress is the percentage of the current layer. Returning false cancels.
///
/// # Errors
/// Refuses invalid names, unconfirmed pulls or deletions, unavailable peers, missing
/// installations and runtime replies that do not report completion.
pub async fn run(
    name: &str,
    action: Action,
    confirmed: bool,
    progress: impl FnMut(u64) -> bool,
) -> Result<(), Failure> {
    let (path, body) = payload(name, action, confirmed)?;
    let change = async {
        if action != Action::Download {
            identity(OLLAMA, name, &format!("@ollama/{name}"))
                .await
                .ok_or(Failure::Missing)?;
        }
        if action == Action::Delete {
            super::transport::delete_tag(path, body)
                .await
                .map_err(|_| Failure::Deletion)?;
            let tags = super::query(OLLAMA, "/api/tags", None)
                .await
                .ok_or(Failure::Deletion)?;
            return absent(&tags, name).then_some(()).ok_or(Failure::Deletion);
        }
        let (reply, _guard) = connected(OLLAMA, path, Some(body))
            .await
            .map_err(|_| Failure::Runtime)?;
        let stream = reply
            .into_body()
            .into_data_stream()
            .map_err(std::io::Error::other);
        read(StreamReader::new(stream), action, progress).await
    };
    let limit = if action == Action::Download {
        Duration::from_hours(6)
    } else {
        Duration::from_mins(5)
    };
    tokio::time::timeout(limit, change)
        .await
        .map_err(|_| Failure::Incomplete)?
}

async fn read(
    mut input: impl AsyncBufRead + Unpin,
    action: Action,
    mut progress: impl FnMut(u64) -> bool,
) -> Result<(), Failure> {
    let mut buf = vec![];
    let mut previous = None;
    loop {
        buf.clear();
        let count = (&mut input)
            .take(8193)
            .read_until(b'\n', &mut buf)
            .await
            .map_err(|_| Failure::Incomplete)?;
        if count == 0 || count > 8192 {
            return Err(Failure::Incomplete);
        }
        let frame: Value = serde_json::from_slice(&buf).map_err(|_| Failure::Incomplete)?;
        if !frame["error"].is_null() {
            return Err(Failure::Incomplete);
        }
        if action != Action::Download {
            return (frame["done"] == true)
                .then_some(())
                .ok_or(Failure::Incomplete);
        }
        if frame["status"] == "success" {
            return Ok(());
        }
        if let (Some(done), Some(total)) = (frame["completed"].as_u64(), frame["total"].as_u64())
            && let Some(percent) = done.saturating_mul(100).checked_div(total)
            && percent <= 100
            && previous != Some(percent)
        {
            if !progress(percent) {
                return Err(Failure::Incomplete);
            }
            previous = Some(percent);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_only_target_local_tags_and_downloads_require_confirmation() {
        for name in [
            "https://example.com/model",
            "host:80/a",
            "host.tld/m",
            "a/b/c",
            "model:tag:cloud",
            "model:CLOUD",
            "model:7b-cloud",
            "model-cloud:7b",
            "../tag",
            "tag\n",
            "",
            &"a".repeat(129),
        ] {
            assert!(matches!(
                payload(name, Action::Download, true),
                Err(Failure::Name)
            ));
        }
        let name = "publisher/model3.2:4b-q4_K_M";
        assert!(matches!(
            payload(name, Action::Download, false),
            Err(Failure::Confirmation)
        ));
        assert_eq!(
            payload(name, Action::Download, true).unwrap().0,
            "/api/pull"
        );
        assert_eq!(
            payload(name, Action::Load, false).unwrap().1["keep_alive"],
            "5m"
        );
        assert_eq!(
            payload(name, Action::Unload, false).unwrap(),
            (
                "/api/generate",
                json!({"model":name,"keep_alive":0,"stream":false})
            )
        );
    }

    #[test]
    fn delete_requires_confirmation_and_verified_absence() {
        let name = "sample:7b";
        assert!(matches!(
            payload(name, Action::Delete, false),
            Err(Failure::Confirmation)
        ));
        assert!(matches!(
            payload("sample:cloud", Action::Delete, true),
            Err(Failure::Name)
        ));
        assert_eq!(
            payload(name, Action::Delete, true).unwrap(),
            ("/api/delete", json!({"model":name}))
        );
        assert!(!absent(&json!({"models":[{"model":name}]}), name));
        assert!(!absent(&json!({"models":[{}]}), name));
        assert!(!absent(&json!({}), name));
        assert!(absent(&json!({"models":[{"model":"sample:other"}]}), name));
        assert!(absent(&json!({"models":[]}), name));
    }

    #[tokio::test]
    async fn pull_reports_layer_progress_and_requires_success() {
        let stream = b"{\"total\":8,\"completed\":4}\n{\"status\":\"success\"}";
        let mut seen = vec![];
        read(&stream[..], Action::Download, |p| {
            seen.push(p);
            true
        })
        .await
        .unwrap();
        assert_eq!(seen, [50]);
        assert!(
            read(&stream[..], Action::Download, |_| false)
                .await
                .is_err()
        );
        for reply in [
            "",
            "{}",
            r#"{"done":true}"#,
            r#"{"error":"failed","status":"success"}"#,
            &"x".repeat(9000),
        ] {
            assert!(
                read(reply.as_bytes(), Action::Download, |_| true)
                    .await
                    .is_err()
            );
        }
        assert!(
            read(&br#"{"done":true}"#[..], Action::Unload, |_| true)
                .await
                .is_ok()
        );
    }
}
