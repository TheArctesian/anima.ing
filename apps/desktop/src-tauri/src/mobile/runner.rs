//! The client-local read command for the runner report (OD-14).

use tauri::Manager;

#[tauri::command]
pub async fn runner_capabilities_read<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
) -> Result<serde_json::Value, &'static str> {
    app.state::<tauri_plugin_runner::Runner<R>>().read().await
}

#[cfg(target_os = "android")]
#[tauri::command]
pub async fn android_workload(
    webview: tauri::Webview,
    origin: String,
    action: String,
) -> Result<serde_json::Value, &'static str> {
    let args = match action.as_str() {
        "status" | "stop" => serde_json::json!({"action": action}),
        "store" | "sha256" | "linux" | "stop-linux" | "remote" | "apps" | "deploy-valkey"
        | "deploy-caddy" | "start-valkey" | "start-caddy" | "stop-valkey" | "stop-caddy"
        | "remove-valkey" | "remove-caddy" => {
            super::metrics::workload_start(&webview, &origin, &action)
                .await
                .ok_or("Connect to the enrolled hub before starting a workload.")?
        }
        _ => return Err("Unsupported Android workload"),
    };
    webview
        .state::<tauri_plugin_runner::Runner<tauri::Wry>>()
        .workload(args)
        .await
}

#[cfg(target_os = "android")]
pub(crate) async fn stop<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    let _ = app
        .state::<tauri_plugin_runner::Runner<R>>()
        .workload(serde_json::json!({"action":"stop"}))
        .await;
}

#[cfg(target_os = "ios")]
pub(crate) fn stop<R: tauri::Runtime>(_: &tauri::AppHandle<R>) -> std::future::Ready<()> {
    crate::phone_link::jobs(std::path::Path::new(""), 0);
    std::future::ready(())
}
