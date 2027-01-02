use tauri_build::{AppManifest, Attributes};

/// Generates `allow-*` permissions for the shell commands so the capability files list them.
const APP_COMMANDS: &[&str] = &[
    "access_token_read",
    "access_token_write",
    "access_token_clear",
    "cloud_sign_in_start",
    "cloud_sign_in_poll",
    "cloud_sign_in_resume",
    "cloud_sign_out",
    "mobile_metrics_enrolled",
    "mobile_metrics_enrol",
    "mobile_metrics_push",
    "cloud_sign_in_session",
    "cloud_account_delete_page",
    "cloud_apple_solo",
    "cloud_apple_subscribe",
    "cloud_apple_restore",
    "cloud_apple_manage",
    "cloud_hub",
    "cloud_hub_access",
    "cloud_hub_usage",
    "cloud_hub_vpn",
    "cloud_hub_apps",
    "cloud_vpn_operation",
    "cloud_device",
    "builder_token_read",
    "builder_token_write",
    "builder_token_clear",
    "builder_tools_check",
    "builder_checkout",
    "builder_gates_run",
    "builder_bundle",
    "builder_cancel",
    "builder_release_files",
    "builder_upload",
    "agent_threads_list",
    "agent_threads_watch",
    "agent_thread_read",
    "agent_runner_call",
    "agent_runner_watch",
    "agent_thread_notify",
    "model_chat_models",
    "model_chat_accounts",
    "model_chat_send",
    "model_chat_cancel",
    "model_chat_endpoints",
    "model_chat_manage",
    "mcp_agents_read",
    "mcp_agents_check",
    "mcp_agents_change",
    "mcp_permissions_read",
    "mcp_permissions_write",
    "settings_file_read",
    "settings_file_write",
    "settings_file_open",
    "process_log_folder_open",
    "sharing_settings_open",
    "this_machine_read",
    "this_machine_addresses",
    "daemon_bundled",
    "daemon_tools",
    "daemon_enrollment",
    "daemon_install",
    "daemon_location",
    "daemon_precedence",
    "daemon_remove",
    "daemon_applications_state",
    "daemon_applications_turn",
    "daemon_keychain_waits",
    "daemon_update_notice",
    "daemon_update_state",
    "local_hub_carried",
    "local_hub_install",
    "local_hub_remove",
    "local_hub_status",
    "local_hub_start",
    "local_hub_stop",
    "local_hub_account",
    "local_hub_totp_new",
    "local_hub_account_create",
    "local_hub_key_save",
    "link_join",
    "link_status",
    "link_leave",
    "exit_cloud",
    "link_exit",
    "link_ports",
    "link_access",
    "hub_listener_check",
    "command_line_read",
    "command_line_install",
    "command_line_remove",
    "command_line_computer",
    "command_line_adopt",
    "command_line_sign_out",
    "system_browser_open",
    "runner_capabilities_read",
    "android_workload",
    "haptic_play",
    "remote_display_open",
    "remote_display_send",
    "remote_display_place",
    "remote_display_close",
    "phone_name_read",
    "mobile_preview_open",
    "mobile_preview_close",
    "stay_awake_read",
    "stay_awake_choose",
    "stay_awake_floor",
    "stay_awake_lid_set_up",
    "stay_awake_lid_remove",
    "voice_read",
    "voice_microphone_ask",
    "voice_speech_on",
    "voice_talk",
    "voice_off",
    "voice_settings_open",
    "web_view_pinning",
    "web_view_open",
    "web_view_preview_handoff",
    "workspace_forward_start",
    "workspace_forward_stop",
    "web_view_place",
    "web_view_show",
    "web_view_go",
    "web_view_pin",
    "web_view_pop_out",
    "web_view_close",
    "web_certificate_read",
    "update_download",
    "update_restart_facts",
];

/// Links the Go device link that `link/build-phone.sh` built for this phone target (mobile plan M3-1,
/// MOB-031): a static archive for iOS, a shared library for Android, which also goes beside the app's own
/// library in the Android project. A desktop target needs nothing: it runs the `anima-link` program.
fn link_phone_library() {
    let target = std::env::var("TARGET").unwrap_or_default();
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if os != "ios" && os != "android" {
        return;
    }
    let manifest = std::path::PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"),
    );
    let folder = manifest.join("../../../target/phonelink").join(&target);
    let file = if os == "ios" {
        "libphonelink.a"
    } else {
        "libphonelink.so"
    };
    println!("cargo:rerun-if-changed={}", folder.join(file).display());
    assert!(
        folder.join(file).is_file(),
        "the device link for {target} is not built: run link/build-phone.sh {target}"
    );
    println!("cargo:rustc-link-search=native={}", folder.display());
    if os == "ios" {
        println!("cargo:rustc-link-lib=static=phonelink");
        return;
    }
    println!("cargo:rustc-link-lib=dylib=phonelink");
    let libraries = manifest.join("gen/android/app/src/main/jniLibs/arm64-v8a");
    std::fs::create_dir_all(&libraries).expect("create the Android native libraries directory");
    std::fs::copy(folder.join(file), libraries.join(file))
        .expect("copy the phone link into the Android package");
}

// The system service is built for the target, never executed by the build.
fn router() {
    use std::{env, path::PathBuf, process::Command};
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if !matches!(os.as_str(), "linux" | "macos") {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let arch = if env::var("CARGO_CFG_TARGET_ARCH").unwrap() == "aarch64" {
        "arm64"
    } else {
        "x86_64"
    };
    println!("cargo:rerun-if-changed=../../../link/cmd/exit-router");
    println!("cargo:rerun-if-changed=../../../deploy/exits/bundle.sh");
    println!("cargo:rerun-if-env-changed=ANIMA_EXIT_ARCHIVE");
    if env::var("PROFILE").as_deref() != Ok("release")
        && env::var_os("ANIMA_EXIT_ARCHIVE").is_none()
    {
        for file in ["router", "archive", "bundle"] {
            std::fs::write(out.join(file), []).unwrap();
        }
        return;
    }
    assert!(
        Command::new("go")
            .current_dir("../../../link")
            .env("GOOS", if os == "macos" { "darwin" } else { "linux" })
            .env("GOARCH", if arch == "arm64" { "arm64" } else { "amd64" })
            .env("CGO_ENABLED", "0")
            .args(["build", "-trimpath", "-ldflags=-s -w", "-o"])
            .arg(out.join("router"))
            .arg("./cmd/exit-router")
            .status()
            .unwrap()
            .success()
    );
    assert!(
        Command::new("/bin/sh")
            .args(["../../../deploy/exits/bundle.sh", &os, arch])
            .arg(out)
            .status()
            .unwrap()
            .success()
    );
}

fn main() {
    router();
    link_phone_library();
    tauri_build::try_build(
        Attributes::new().app_manifest(AppManifest::new().commands(APP_COMMANDS)),
    )
    .expect("failed to run tauri-build");
}
