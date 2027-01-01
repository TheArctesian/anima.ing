//! The runner against a hub played by the test (K12, TH216): the channel after the handshake, a
//! run from `start` to `ended` with the helpers of the real program, the install, the refresh of
//! a sign-in, and the dial.

#[cfg(target_os = "linux")]
mod account_health;
#[cfg(target_os = "linux")]
mod channel;
#[cfg(target_os = "linux")]
mod dial;
#[cfg(target_os = "linux")]
mod drive;
#[cfg(target_os = "linux")]
mod given;
#[cfg(target_os = "linux")]
mod install;
#[cfg(target_os = "linux")]
mod login;
#[cfg(target_os = "linux")]
mod refresh;
#[cfg(target_os = "linux")]
mod renewal;
#[cfg(target_os = "linux")]
mod runs;
#[cfg(target_os = "linux")]
mod sessions;

#[cfg(not(target_os = "linux"))]
#[test]
fn th216_unsupported_hosts_refuse_startup_and_health_checks() {
    for args in [vec![], vec!["health"], vec!["ready"]] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_anima-runner"))
            .args(args)
            .output()
            .expect("launch the runner");
        assert!(!output.status.success());
        assert_eq!(output.stdout, [] as [u8; 0]);
        assert!(String::from_utf8_lossy(&output.stderr).contains("requires a Linux container"));
    }
}
