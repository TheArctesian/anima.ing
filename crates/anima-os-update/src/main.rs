#[cfg(target_os = "linux")]
mod automatic;
#[cfg(target_os = "linux")]
mod boot;
#[cfg(target_os = "linux")]
mod command;
#[cfg(target_os = "linux")]
mod download;
#[cfg(target_os = "linux")]
mod feed;
#[cfg(any(target_os = "linux", test))]
mod link_request;
#[cfg(target_os = "linux")]
mod quarantine;
#[cfg(target_os = "linux")]
mod remote;
#[cfg(target_os = "linux")]
mod state;
#[cfg(target_os = "linux")]
mod unattended;
#[cfg(target_os = "linux")]
mod update;
#[cfg(target_os = "linux")]
mod window;

#[cfg(target_os = "linux")]
use std::{path::Path, process::ExitCode};

#[cfg(target_os = "linux")]
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Maintenance(#[from] anima_os_maintenance::Error),
    #[error("The update changed. Review it again before restarting.")]
    ReviewChanged,
    #[error("{0}")]
    Refused(&'static str),
    #[error("The running system is not proven yet. Its boot files were not copied.")]
    NotProven,
    #[error("An update is already running. Wait for it to finish.")]
    Busy,
    #[error("The update could not access local storage. Check available space and retry.")]
    Io(#[from] std::io::Error),
    #[error("The update metadata is invalid.")]
    Json(#[from] serde_json::Error),
    #[error("The update server could not be reached securely. Check connectivity and retry.")]
    Network(#[from] reqwest::Error),
}

#[cfg(target_os = "linux")]
type Result<T> = std::result::Result<T, Error>;

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    let outcome = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(Error::Io)
        .and_then(|runtime| runtime.block_on(run()));
    match outcome {
        Ok(value) => {
            println!("{}", serde_json::json!({"ok":true,"value":value}));
            ExitCode::SUCCESS
        }
        Err(error) => {
            let mut value = serde_json::json!({"ok":false,"error":error.to_string()});
            if matches!(error, Error::ReviewChanged) {
                value["code"] = serde_json::json!("REVIEW_CHANGED");
            }
            println!("{value}");
            match error {
                Error::NotProven => ExitCode::from(3),
                Error::Busy => ExitCode::from(4),
                _ => ExitCode::FAILURE,
            }
        }
    }
}

#[cfg(target_os = "linux")]
async fn run() -> Result<serde_json::Value> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let [operation, manifest, flag, key, profiles @ ..] = args.as_slice()
        && operation == "verify"
        && flag == "--key"
    {
        return verify(Path::new(manifest), Path::new(key), profiles).await;
    }
    if !nix::unistd::Uid::effective().is_root() {
        return Err(Error::Refused("Local owner authentication required."));
    }
    if args == ["boot-copy"] {
        return boot::copy::run().await;
    }
    if args == ["remote-link"] {
        return serve_link().await;
    }
    if let Some(outcome) = window::dispatch(&args).await {
        return outcome;
    }
    if let Some(outcome) = unattended::dispatch(&args).await {
        return outcome;
    }
    let (action, review) = match args.as_slice() {
        [action] => (action.as_str(), None),
        [action, flag, revision]
            if flag == "--review"
                && matches!(
                    action.as_str(),
                    "activate"
                        | "rollback"
                        | "remote-activate"
                        | "remote-rollback"
                        | "remote-activate-run"
                        | "remote-rollback-run"
                ) =>
        {
            (action.as_str(), Some(revision.as_str()))
        }
        _ => {
            return Err(Error::Refused(
                "Choose status, check, automatic, download, activate, rollback, schedule-activation, cancel-activation, unattended, boot-copy, health or failure.",
            ));
        }
    };
    state::prepare()?;
    if let Some(action) = action.strip_prefix("remote-") {
        return remote::dispatch(action, review).await;
    }
    if action == "status" {
        return state::reviewed_status();
    }
    let lease = maintenance(action).await?;
    let _lock = state::writer()?;
    if let Some(review) = review {
        state::require_review(action, review)?;
    }
    update::dispatch(action, lease).await
}

/// `verify MANIFEST --key KEY [--profiles SET]`: the signed release that the manifest authorizes.
/// With no `--profiles`, the rules of the legacy feed apply, as before the sets (OS3-R21).
#[cfg(target_os = "linux")]
async fn verify(manifest: &Path, key: &Path, profiles: &[String]) -> Result<serde_json::Value> {
    let followed = match profiles {
        [] => feed::Feed::Legacy,
        [flag, set] if flag == "--profiles" => feed::Feed::of_installed(Some(set))?,
        _ => {
            return Err(Error::Refused(
                "Choose verify MANIFEST --key KEY, optionally with --profiles SET.",
            ));
        }
    };
    let bytes = state::read_bounded(manifest, 65536)?;
    Ok(serde_json::to_value(
        feed::verify(&bytes, key, &followed, feed::now()?).await?,
    )?)
}

#[cfg(not(target_os = "linux"))]
fn main() -> std::process::ExitCode {
    println!("{{\"ok\":false,\"error\":\"Anima OS updates are supported only on Linux.\"}}");
    std::process::ExitCode::FAILURE
}

/// The owner's restarts wait for an idle node. The automatic restart of a failed candidate
/// (`failure`) takes no lease, so running work cannot keep a bad system (OS3-R15).
#[cfg(target_os = "linux")]
fn owned_operation(action: &str) -> Option<anima_os_maintenance::Operation> {
    match action {
        "activate" => Some(anima_os_maintenance::Operation::Activate),
        "rollback" => Some(anima_os_maintenance::Operation::Rollback),
        _ => None,
    }
}

#[cfg(target_os = "linux")]
async fn maintenance(action: &str) -> Result<Option<anima_os_maintenance::Lease>> {
    match owned_operation(action) {
        Some(operation) => Ok(Some(anima_os_maintenance::Lease::prepare(operation).await?)),
        None => Ok(None),
    }
}

#[cfg(target_os = "linux")]
async fn serve_link() -> Result<serde_json::Value> {
    use std::io::Write as _;
    std::io::stdout().write_all(b"ANIMA-UPDATE/1 status check download activate rollback\n")?;
    std::io::stdout().flush()?;
    let request = link_request::read(std::io::stdin().lock())
        .ok_or(Error::Refused("Invalid update request."))?;
    if let Some(args) = request.window {
        window::dispatch(&args)
            .await
            .ok_or(Error::Refused("Invalid update window."))??;
        return Ok(serde_json::json!({"requested":true}));
    }
    if let Some(enabled) = request.unattended {
        // Only the owner's choice is written; no attempt, so no restart, runs from the socket.
        let choice = if enabled { "on" } else { "off" };
        unattended::dispatch(&["unattended".to_owned(), choice.to_owned()])
            .await
            .ok_or(Error::Refused("Invalid update request."))??;
        return Ok(serde_json::json!({"requested":true,"enabled":enabled}));
    }
    let mut value = remote::dispatch(&request.action, request.review.as_deref()).await?;
    if request.action == "status" {
        value["windowControl"] = serde_json::json!(true);
        value["unattendedControl"] = serde_json::json!(true);
    }
    Ok(value)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::owned_operation;

    #[test]
    fn only_the_owners_restarts_wait_for_an_idle_node() {
        assert!(owned_operation("activate").is_some());
        assert!(owned_operation("rollback").is_some());
        for action in ["failure", "health", "check", "automatic", "download"] {
            assert!(owned_operation(action).is_none(), "{action}");
        }
    }
}
