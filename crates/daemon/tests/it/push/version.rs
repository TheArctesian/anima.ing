//! R-122, R-897.

use super::feed;
use crate::fake_hub::FakeHub;
use crate::kit::{at, rig, year};

#[tokio::test]
async fn r_122_rol_051_each_batch_carries_the_build_and_only_a_release_version() {
    let hub = FakeHub::start().await;
    let mut rig = rig(&hub, 1, year());
    feed(&mut rig, 1, 2);
    rig.pusher.push_due(at(30)).await;
    feed(&mut rig, 3, 2);
    rig.pusher.push_due(at(50)).await;
    let pushes = hub.seen("push");
    assert_eq!(pushes.len(), 2);
    let release = option_env!("ANIMA_DAEMON_RELEASE");
    for seen in &pushes {
        assert_eq!(
            seen.body.get("daemonVersion").and_then(|v| v.as_str()),
            release,
            "a build with no release version sends no version, never the crate version"
        );
        let build = &seen.body["daemonBuild"];
        assert_eq!(build["versionKnown"], release.is_some());
        assert_eq!(build["architecture"], std::env::consts::ARCH);
        assert_eq!(build["commit"].as_str(), option_env!("ANIMA_DAEMON_COMMIT"));
        assert_eq!(
            build["updater"], "none",
            "no second unit, no distribution read yet"
        );
        assert!(
            seen.body.get("update").is_none(),
            "no update function (ROL-044)"
        );
    }
}

#[tokio::test]
async fn aos_030_a_daemon_on_anima_os_says_that_the_image_replaces_it() {
    let hub = FakeHub::start().await;
    let mut rig = rig(&hub, 1, year());
    rig.pusher
        .accept(anima_daemon::push::Event::Distribution("anima".to_owned()));
    feed(&mut rig, 1, 2);
    rig.pusher.push_due(at(30)).await;
    let pushes = hub.seen("push");
    assert_eq!(pushes[0].body["daemonBuild"]["updater"], "anima_os");
}

/// HMD-055: the desktop app reads this line, so it needs no home folder, token or network.
#[test]
fn hmd_055_the_program_prints_the_same_version_with_an_empty_environment() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_anima-daemon"))
        .arg("--version")
        .env_clear()
        .output()
        .expect("the daemon runs");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("anima-daemon {}\n", env!("CARGO_PKG_VERSION"))
    );
}
