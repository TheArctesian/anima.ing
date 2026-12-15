//! Bind a paid order to the signed Linux Link release matching this app.
use release_record::{Expected, Program, Target};
use tauri::{Manager, Runtime, Webview};
use updater_signature::PublicKey;

async fn fetch(url: String) -> Option<Vec<u8>> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .ok()?;
    let mut response = client.get(url).send().await.ok()?.error_for_status().ok()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if bytes.len() + chunk.len() > 1024 * 1024 {
            return None;
        }
        bytes.extend_from_slice(&chunk);
    }
    Some(bytes)
}

pub(super) async fn prepare<R: Runtime>(webview: &Webview<R>, input: &str) -> Option<String> {
    let mut order: serde_json::Value = serde_json::from_str(input).ok()?;
    if order.as_object()?.keys().any(|key| {
        !matches!(
            key.as_str(),
            "action"
                | "invite"
                | "region"
                | "plan"
                | "token"
                | "name"
                | "confirm"
                | "ceiling"
                | "label"
        )
    }) {
        return None;
    }
    let action = order.get("action")?.as_str()?;
    if !matches!(
        action,
        "create" | "status" | "regions" | "quotes" | "plans" | "destroy"
    ) {
        return None;
    }
    if action == "create" {
        order["ceiling"]
            .as_str()?
            .parse::<u32>()
            .ok()
            .filter(|c| *c > 0)?;
        let app = webview.app_handle();
        let version = app.package_info().version.to_string();
        let key = app
            .config()
            .plugins
            .0
            .get("updater")?
            .get("pubkey")?
            .as_str()?;
        let public = PublicKey::from_key_file(key).ok()?;
        let url = format!("https://releases.anima.ing/linux-x86_64/{version}/release-record.json");
        let bytes = fetch(url.clone()).await?;
        let signature = fetch(format!("{url}.sig")).await?;
        let checked = release_record::check(
            &bytes,
            std::str::from_utf8(&signature).ok()?,
            &public,
            Expected {
                version: version.parse().ok()?,
                target: Target::LinuxX8664,
                program: Program::Link,
            },
        )
        .ok()?;
        order["version"] = version.into();
        order["digest"] = checked.file.sha256.into();
    }
    serde_json::to_string(&order).ok()
}
