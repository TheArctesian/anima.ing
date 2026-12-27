//! The desktop application: the main window and the OS services of macOS and Linux (REPO-003).
//! This file wires; it holds no rules.

mod kept_update;
mod model_chat;
mod restart_facts;
mod update;

use std::sync::Arc;

use tauri::Manager;

#[cfg(target_os = "macos")]
use crate::voice;
use crate::{
    agent_runner, agent_threads, builder, cloud, command_line, command_line_sign_in, daemon,
    hub_listener, keystore, link, local_hub, mcp_agents, mcp_permissions, process_log,
    settings_file, stay_awake, system_browser, system_settings, this_machine, user_folders,
    web_view,
};

/// Starts the desktop application and returns when it ends.
pub fn run() {
    // An AppImage started by the `anima` launcher runs the command line, not the window (INS-005).
    command_line::dispatch::run_if_asked();
    // The dialog plugin's JavaScript API is granted to no web view: only Rust shows its dialogs.
    let app = tauri::Builder::default()
        .plugin(process_log::plugin())
        .plugin(tauri_plugin_dialog::init())
        // Rust only: the page asks the shell, which shows the notification of a thread (THR-059).
        .plugin(tauri_plugin_notification::init());
    // Release desktop builds only: `tauri dev` never checks for or loads an update (UPD-001).
    #[cfg(not(debug_assertions))]
    let app = with_updater(app).plugin(tauri_plugin_process::init());
    let app = app.on_window_event(|window, event| {
        let keep = window.state::<link::exit::Exit>().active();
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        let keep = keep || link::rdp::running();
        // The key of voice control works in each application, also with this window closed (VOC-001).
        #[cfg(target_os = "macos")]
        let keep = keep || voice::listens(window.app_handle());
        if window.label() == "main"
            && keep
            && let tauri::WindowEvent::CloseRequested { api, .. } = event
        {
            api.prevent_close();
            let _ = window.hide();
        }
    });
    let context = tauri::generate_context!();
    user_folders::remember_channel(&context.config().identifier);
    with_state(app)
        .invoke_handler(commands())
        .build(context)
        .expect("the Tauri application failed to start")
        .run(|app, event| on_run_event(app, &event));
}

/// Adds the updater, unless `trial-bundle.sh` built this program (`ANIMA_LOCAL_BUILD`, read when
/// the program is compiled). A trial bundle has no updater: the published version can be lower
/// than its own, and the updater would put it in its place (UPD-001, DEF-001).
#[cfg(not(debug_assertions))]
fn with_updater(app: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    if option_env!("ANIMA_LOCAL_BUILD").is_some() {
        return app;
    }
    app.plugin(tauri_plugin_updater::Builder::new().build())
}

/// The shell's commands; each refuses every web view but the main one (WEB-007).
#[expect(
    clippy::too_many_lines,
    reason = "a list with one line for each command of the shell; it holds no logic"
)]
fn commands() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        keystore::access_token_read,
        cloud::cloud_sign_in_start,
        cloud::cloud_sign_in_poll,
        cloud::cloud_sign_in_resume,
        cloud::cloud_hub,
        cloud::cloud_hub_access,
        cloud::cloud_hub_usage,
        cloud::cloud_hub_vpn,
        cloud::vpn::cloud_vpn_operation,
        cloud::apps::cloud_hub_apps,
        cloud::cloud_device,
        keystore::access_token_write,
        keystore::access_token_clear,
        keystore::builder_token_read,
        keystore::builder_token_write,
        keystore::builder_token_clear,
        builder::builder_tools_check,
        builder::builder_checkout,
        builder::builder_gates_run,
        builder::builder_bundle,
        builder::builder_cancel,
        builder::upload::builder_release_files,
        builder::upload::builder_upload,
        agent_threads::agent_threads_list,
        agent_threads::agent_thread_read,
        agent_threads::watch::agent_threads_watch,
        agent_runner::agent_runner_call,
        agent_runner::agent_runner_watch,
        agent_runner::agent_thread_notify,
        model_chat::model_chat_models,
        model_chat::model_chat_accounts,
        model_chat::model_chat_send,
        model_chat::model_chat_cancel,
        model_chat::endpoints::model_chat_endpoints,
        model_chat::manage::model_chat_manage,
        mcp_agents::mcp_agents_read,
        mcp_agents::mcp_agents_check,
        mcp_agents::mcp_agents_change,
        mcp_permissions::mcp_permissions_read,
        mcp_permissions::mcp_permissions_write,
        settings_file::settings_file_read,
        settings_file::settings_file_write,
        settings_file::settings_file_open,
        process_log::process_log_folder_open,
        system_settings::sharing_settings_open,
        this_machine::this_machine_read,
        this_machine::this_machine_addresses,
        daemon::daemon_bundled,
        daemon::tools::daemon_tools,
        daemon::enrollment::daemon_enrollment,
        daemon::daemon_install,
        daemon::location::daemon_location,
        daemon::daemon_precedence,
        daemon::daemon_remove,
        daemon::manage_applications::daemon_applications_state,
        daemon::manage_applications::daemon_applications_turn,
        daemon::at_start::daemon_update_notice,
        daemon::keychain::daemon_keychain_waits,
        local_hub::local_hub_carried,
        local_hub::local_hub_install,
        local_hub::local_hub_remove,
        local_hub::local_hub_status,
        local_hub::local_hub_start,
        local_hub::local_hub_stop,
        local_hub::account::local_hub_account,
        local_hub::account::local_hub_totp_new,
        local_hub::account::local_hub_account_create,
        local_hub::account::local_hub_key_save,
        link::link_join,
        link::link_status,
        link::link_leave,
        link::exit::exit_cloud,
        link::exit::link_exit,
        link::session::link_session_key,
        link::session::link_session_open,
        link::open_ports::link_ports,
        link::access::link_access,
        hub_listener::hub_listener_check,
        command_line::command_line_read,
        command_line::command_line_install,
        command_line::command_line_remove,
        command_line_sign_in::command_line_computer,
        command_line_sign_in::command_line_adopt,
        command_line_sign_in::command_line_sign_out,
        system_browser::system_browser_open,
        stay_awake::stay_awake_read,
        stay_awake::stay_awake_choose,
        stay_awake::stay_awake_floor,
        stay_awake::stay_awake_lid_set_up,
        stay_awake::stay_awake_lid_remove,
        #[cfg(target_os = "macos")]
        voice::commands::voice_read,
        #[cfg(target_os = "macos")]
        voice::commands::voice_microphone_ask,
        #[cfg(target_os = "macos")]
        voice::commands::voice_speech_on,
        #[cfg(target_os = "macos")]
        voice::commands::voice_talk,
        #[cfg(target_os = "macos")]
        voice::commands::voice_settings_open,
        web_view::commands::web_view_pinning,
        web_view::commands::web_view_open,
        web_view::preview::web_view_preview_handoff,
        web_view::forward::workspace_forward_start,
        web_view::forward::workspace_forward_stop,
        web_view::commands::web_view_place,
        web_view::commands::web_view_show,
        web_view::commands::web_view_go,
        web_view::commands::web_view_pin,
        web_view::commands::web_view_pop_out,
        web_view::commands::web_view_close,
        web_view::commands::web_certificate_read,
        update::update_download,
        restart_facts::update_restart_facts,
    ]
}

/// Gives the application the state that its commands share, and what runs once at its start.
fn with_state(app: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    app.manage(web_view::Tabs::default())
        .manage(web_view::forward::Forwards::default())
        .manage(agent_runner::Watching::default())
        .manage(agent_threads::watch::Watching::default())
        .manage(cloud::Cloud::default())
        .manage(builder::Running::default())
        .manage(builder::Bundled::default())
        .manage(daemon::Installing::default())
        .manage(daemon::Notices::default())
        .manage(local_hub::Changing::default())
        .manage(local_hub::Replacements::default())
        .manage(link::exit::Exit::default())
        .manage(link::Changing::default())
        .manage(link::session::Viewers::default())
        .manage(Arc::new(link::DeviceLink::default()))
        .manage(update::Downloaded::default())
        .setup(|app| {
            tauri::async_runtime::spawn(keystore::forget_retired_updater_key());
            stay_awake::start(app.handle());
            #[cfg(target_os = "macos")]
            voice::start(app.handle());
            link::start(app.handle());
            #[cfg(target_os = "linux")]
            command_line::refresh_at_start();
            local_hub::update::at_start(&app.state::<local_hub::Changing>());
            daemon::update_at_start(app.handle());
            Ok(())
        })
}

/// No build step, agent run, device link or stay-awake hold outlives the app (BLD-026,
/// MET-019, AWK-007, S6 2.6). A downloaded update is installed last, once the programs of the
/// bundle that the app runs have stopped (UPD-003). The banner's list of what a restart stops
/// reads these same states (`restart_facts::update_restart_facts`, UPD-013).
fn on_run_event(app: &tauri::AppHandle, event: &tauri::RunEvent) {
    if matches!(event, tauri::RunEvent::WindowEvent { label, event: tauri::WindowEvent::Destroyed, .. } if label == web_view::MAIN)
    {
        app.state::<agent_threads::watch::Watching>().stop();
    }
    if matches!(event, tauri::RunEvent::Exit) {
        app.state::<agent_threads::watch::Watching>().stop();
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        link::rdp::close();
        #[cfg(target_os = "linux")]
        link::wayvnc::close();
        #[cfg(target_os = "macos")]
        voice::stop(app);
        app.state::<builder::Running>().cancel();
        app.state::<daemon::Installing>().stop();
        link::shutdown(&app.state::<Arc<link::DeviceLink>>());
        if let Some(stay_awake) = app.try_state::<stay_awake::StayAwake>() {
            stay_awake.release();
        }
        app.state::<update::Downloaded>().install();
    }
}

#[cfg(test)]
mod tests;
