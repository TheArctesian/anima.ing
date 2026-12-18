//! The daemon against a local HTTP server standing in for the hub (K8).
//! The tests that keep a token use the Linux token file.

#[cfg(target_os = "linux")]
mod announcements;
#[cfg(target_os = "linux")]
mod device_key;
#[cfg(target_os = "linux")]
mod enrol;
mod fake_hub;
#[cfg(target_os = "linux")]
mod kit;
#[cfg(target_os = "linux")]
mod log;
#[cfg(target_os = "linux")]
mod model_wiring;
#[cfg(unix)]
mod model_work;
#[cfg(target_os = "linux")]
mod old_origin;
#[cfg(unix)]
mod peer;
#[cfg(target_os = "linux")]
mod push;
#[cfg(unix)]
mod readers;
#[cfg(target_os = "linux")]
mod renewal;
#[cfg(unix)]
mod threads;
#[cfg(target_os = "linux")]
mod token_store;
mod transport;
#[cfg(unix)]
mod units;

#[cfg(all(unix, feature = "mobile-inventory"))]
mod mobile_inventory;

#[cfg(target_os = "linux")]
mod screen_sharing;

/// HMD-055: the desktop app reads this line, so it needs no home folder, token or network.
#[test]
fn hmd_055_the_build_revision_and_runtime_environment_do_not_change_the_version_line() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_anima-daemon"))
        .arg("--version")
        .env_clear()
        .env("ANIMA_SOURCE_REVISION", "runtime-override")
        .env("ANIMA_VERSION", "999.999.999")
        .output()
        .expect("the daemon runs");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("anima-daemon {}\n", env!("CARGO_PKG_VERSION"))
    );
    let revision = option_env!("ANIMA_SOURCE_REVISION").filter(|s| !s.is_empty());
    let expected = revision
        .map(|value| format!("source revision {value}\n"))
        .unwrap_or_default();
    assert_eq!(String::from_utf8_lossy(&output.stderr), expected);
}
