//! The mobile application (MOB-002, MOB-031; mobile plan M3-4). This file wires; it holds no rules.

use std::time::SystemTime;

use tauri::{Manager, RunEvent, WindowEvent};

use crate::{cloud, phone_browser, phone_link, phone_resume::Away};

pub(crate) mod account_session;
#[cfg(target_os = "ios")]
mod haptics;
mod metrics;
pub(crate) mod phone_name;
mod preview;
#[cfg(target_os = "ios")]
mod remote_display;
pub(crate) mod runner;
pub(crate) mod tokens;

#[tauri::mobile_entry_point]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_runner::init())
        .plugin(tauri_plugin_workspace_preview::init())
        .plugin(tauri_plugin_keyboard::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_account_session::init())
        .plugin(tauri_plugin_haptics::init())
        .plugin(tauri_plugin_remote_display::init())
        .plugin(tauri_plugin_phone_name::init())
        .manage(cloud::Cloud::default())
        .manage(Away::default())
        .setup(|app| {
            phone_link::manage(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            tokens::access_token_read,
            tokens::access_token_write,
            tokens::access_token_clear,
            phone_link::link_join,
            phone_link::link_status,
            phone_link::hub_listener_check,
            phone_link::link_leave,
            phone_name::phone_name_read,
            cloud::cloud_sign_in_start,
            cloud::cloud_sign_in_poll,
            cloud::cloud_sign_in_resume,
            cloud::cloud_sign_out,
            metrics::mobile_metrics_enrolled,
            metrics::mobile_metrics_enrol,
            metrics::mobile_metrics_push,
            cloud::in_app::cloud_sign_in_session,
            cloud::in_app::cloud_account_delete_page,
            cloud::apple::cloud_apple_solo,
            cloud::apple::cloud_apple_subscribe,
            cloud::apple::cloud_apple_restore,
            cloud::apple::cloud_apple_manage,
            cloud::cloud_hub,
            cloud::cloud_hub_access,
            cloud::cloud_hub_usage,
            phone_browser::system_browser_open,
            runner::runner_capabilities_read,
            #[cfg(target_os = "android")]
            runner::android_workload,
            #[cfg(target_os = "ios")]
            haptics::haptic_play,
            #[cfg(target_os = "ios")]
            remote_display::remote_display_open,
            #[cfg(target_os = "ios")]
            remote_display::remote_display_send,
            #[cfg(target_os = "ios")]
            remote_display::remote_display_place,
            #[cfg(target_os = "ios")]
            remote_display::remote_display_close,
            preview::mobile_preview_open,
            preview::mobile_preview_close,
        ])
        .build(tauri::generate_context!())
        .expect("the Tauri application failed to start")
        // A window's Suspended and Resumed are iOS `sceneWillResignActive` and `sceneWillEnterForeground`. The
        // `RunEvent::Resumed` of the runtime is a wake of the event loop, not a return from the background.
        .run(|app, event| match event {
            RunEvent::WindowEvent {
                event: WindowEvent::Suspended,
                ..
            } => app.state::<Away>().left(SystemTime::now()),
            RunEvent::WindowEvent {
                event: WindowEvent::Resumed,
                ..
            } => phone_link::resume(app, app.state::<Away>().back(SystemTime::now())),
            _ => {}
        });
}
