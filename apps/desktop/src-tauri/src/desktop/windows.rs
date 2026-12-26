//! Windows client entry point (WIN1). Unix host installation and build commands are not registered.
use crate::{
    agent_threads, builder, cloud, command_line, command_line_sign_in, daemon, hub_listener,
    keystore, link, local_hub, mcp_agents, mcp_permissions, process_log, settings_file, stay_awake,
    system_browser, this_machine, user_folders, web_view,
};
use std::sync::Arc;
use tauri::Manager;

#[path = "kept_update.rs"]
mod kept_update;
#[path = "restart_facts.rs"]
mod restart_facts;
#[path = "update.rs"]
mod update;

/// Starts the Windows desktop client with the shared account, device and session UI.
pub fn run() {
    let context = tauri::generate_context!();
    user_folders::remember_channel(&context.config().identifier);
    let app = tauri::Builder::default()
        .plugin(process_log::plugin())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .on_window_event(|window, event| {
            if window.label() == "main"
                && window.state::<link::exit::Exit>().active()
                && let tauri::WindowEvent::CloseRequested { api, .. } = event
            {
                api.prevent_close();
                let _ = window.hide();
            }
        });
    #[cfg(not(debug_assertions))]
    let app = with_updater(app).plugin(tauri_plugin_process::init());
    app.manage(builder::Running::default())
        .manage(builder::Bundled::default())
        .manage(web_view::Tabs::default())
        .manage(web_view::forward::Forwards::default())
        .manage(cloud::Cloud::default())
        .manage(daemon::Installing::default())
        .manage(local_hub::Changing::default())
        .manage(local_hub::Replacements::default())
        .manage(link::exit::Exit::default())
        .manage(link::Changing::default())
        .manage(link::session::Viewers::default())
        .manage(Arc::new(link::DeviceLink::default()))
        .manage(update::Downloaded::default())
        .setup(|app| {
            fit_screen(app.handle());
            tauri::async_runtime::spawn(keystore::forget_retired_updater_key());
            stay_awake::start(app.handle());
            local_hub::update::at_start(&app.state::<local_hub::Changing>());
            link::start(app.handle());
            Ok(())
        })
        .invoke_handler(commands())
        .build(context)
        .expect("the Windows application failed to start")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                app.state::<builder::Running>().cancel();
                link::shutdown(&app.state::<Arc<link::DeviceLink>>());
                app.state::<daemon::Installing>().stop();
                if let Some(stay_awake) = app.try_state::<stay_awake::StayAwake>() {
                    stay_awake.release();
                }
                // Last, as in `desktop.rs`: the bytes are installed after the link stops (UPD-003).
                app.state::<update::Downloaded>().install();
            }
        });
}

/// Native Windows commands, granted only to the main webview.
#[expect(
    clippy::too_many_lines,
    reason = "one line per registered shell command, with no business logic"
)]
fn commands() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        builder::builder_tools_check,
        builder::builder_checkout,
        builder::builder_gates_run,
        builder::builder_bundle,
        builder::builder_cancel,
        builder::upload::builder_release_files,
        builder::upload::builder_upload,
        keystore::builder_token_read,
        keystore::builder_token_write,
        keystore::builder_token_clear,
        keystore::access_token_read,
        keystore::access_token_write,
        keystore::access_token_clear,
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
        stay_awake::stay_awake_read,
        stay_awake::stay_awake_choose,
        stay_awake::stay_awake_floor,
        stay_awake::stay_awake_lid_set_up,
        stay_awake::stay_awake_lid_remove,
        daemon::daemon_bundled,
        daemon::tools::daemon_tools,
        daemon::daemon_install,
        daemon::location::daemon_location,
        daemon::daemon_precedence,
        daemon::daemon_remove,
        command_line::command_line_read,
        command_line::command_line_install,
        command_line::command_line_remove,
        command_line_sign_in::command_line_computer,
        command_line_sign_in::command_line_adopt,
        command_line_sign_in::command_line_sign_out,
        agent_threads::agent_threads_list,
        agent_threads::agent_thread_read,
        mcp_agents::mcp_agents_read,
        mcp_agents::mcp_agents_check,
        mcp_agents::mcp_agents_change,
        mcp_permissions::mcp_permissions_read,
        mcp_permissions::mcp_permissions_write,
        settings_file::settings_file_read,
        settings_file::settings_file_write,
        settings_file::settings_file_open,
        process_log::process_log_folder_open,
        this_machine::this_machine_read,
        system_browser::system_browser_open,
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
        link::exit::link_exit,
        link::session::link_session_key,
        link::session::link_session_open,
        link::exit::exit_cloud,
        link::link_join,
        link::link_status,
        link::link_leave,
        link::open_ports::link_ports,
        link::access::link_access,
        hub_listener::hub_listener_check,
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

/// Local trial builds never replace themselves with a published release (UPD-001).
#[cfg(not(debug_assertions))]
fn with_updater(app: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    if option_env!("ANIMA_LOCAL_BUILD").is_some() {
        return app;
    }
    app.plugin(tauri_plugin_updater::Builder::new().build())
}

/// Keep navigation reachable when the default window is larger than a VM or laptop screen.
fn fit_screen(app: &tauri::AppHandle) {
    let Some(window) = app.get_webview_window(web_view::MAIN) else {
        return;
    };
    let (Ok(size), Ok(Some(monitor))) = (window.outer_size(), window.current_monitor()) else {
        return;
    };
    if size.width > monitor.size().width || size.height > monitor.size().height {
        let _ = window.maximize();
    }
}
