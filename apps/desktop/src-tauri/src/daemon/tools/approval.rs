//! Only a local, exact package approval crosses the desktop boundary.
use super::{DaemonError, Installing, Run, carried, from_main, here, run};
use std::time::Duration;
use tauri::{Runtime, State, Webview};

fn valid(request: &str) -> bool {
    let digest = request.strip_prefix("disable-").unwrap_or(request);
    request == "review" || (digest.len() == 64 && digest.bytes().all(|c| c.is_ascii_hexdigit()))
}

#[tauri::command]
pub async fn daemon_tools<R: Runtime>(
    webview: Webview<R>,
    installing: State<'_, Installing>,
    request: String,
) -> Result<serde_json::Value, DaemonError> {
    from_main(webview.label())?;
    if !valid(&request) {
        return Err(DaemonError::Failed);
    }
    let claim = installing.claim()?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut local = here(carried()?)?;
        #[cfg(unix)]
        if !super::placement::file_trusted(&local.source, local.user)
            || !super::signature::sealed_by(
                &local.source,
                &super::signature::checked_signer(&local.source),
            )
        {
            return Err(DaemonError::Untrusted);
        }
        #[cfg(windows)]
        anima_windows::files::read(&local.source, false).map_err(|_| DaemonError::Untrusted)?;
        if let Some(path) = std::env::var_os("PATH") {
            local.env.push(("PATH", path));
        }
        let call = Run {
            program: &local.source,
            args: &["threads", "tools", &request],
            input: None,
            env: &local.env,
            deadline: Duration::from_secs(360),
            stop: &claim.stop,
        };
        if request != "review" {
            run::run(&call).map_err(|e| DaemonError::of_run(e, DaemonError::Failed))?;
            return Ok(serde_json::Value::Null);
        }
        let bytes = run::output(&call, 4096).map_err(|_| DaemonError::Failed)?;
        serde_json::from_slice(&bytes).map_err(|_| DaemonError::Failed)
    })
    .await
    .unwrap_or(Err(DaemonError::Failed))
}

#[test]
fn review_accepts_only_a_digest_or_fixed_operation() {
    assert!(valid("review"));
    assert!(valid(&"b".repeat(64)));
    assert!(valid(&format!("disable-{}", "0".repeat(64))));
    for input in [
        "",
        "review --force",
        "https://example.com",
        "../codex",
        "disable-review",
    ] {
        assert!(!valid(input));
    }
}
