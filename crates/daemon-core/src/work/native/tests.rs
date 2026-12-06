use std::{
    net::{IpAddr, Ipv4Addr},
    path::PathBuf,
};

use uuid::Uuid;

use super::{RUNNER, Walls, anchor, folder_name, is_folder_name, profile, steps_of};
use crate::work::socket::Steps;

const SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn walls() -> Walls {
    Walls {
        job: PathBuf::from("/private/var/anima-jobs/jobs/x-1"),
        writable: vec![PathBuf::from("/private/var/anima-jobs/home")],
        hidden: vec![PathBuf::from(
            "/Users/person/Library/Application Support/anima-daemon",
        )],
        sockets: Vec::new(),
    }
}

fn runner(version: &str, sha256: &str) -> Steps {
    Steps::Runner {
        version: version.to_owned(),
        sha256: sha256.to_owned(),
    }
}

#[test]
fn a_mac_runs_the_runner_of_macos_with_the_checked_values() {
    let (script, environment) = steps_of(&runner("2.330.0", SHA), "aarch64").unwrap();
    assert_eq!(script, RUNNER);
    assert!(script.contains("actions-runner-osx-"));
    assert!(environment.contains(&("ANIMA_RUNNER_ARCH", "arm64".to_owned())));
    assert!(environment.contains(&("ANIMA_RUNNER_SHA256", SHA.to_owned())));
}

#[test]
fn a_mac_refuses_steps_that_a_container_refuses() {
    assert!(steps_of(&runner("2.330.0", "not-a-digest"), "aarch64").is_none());
    assert!(steps_of(&runner("latest", SHA), "aarch64").is_none());
    assert!(steps_of(&runner("2.330.0", SHA), "powerpc").is_none());
}

#[test]
fn the_secret_never_goes_on_a_command_line() {
    assert!(RUNNER.contains("export ACTIONS_RUNNER_INPUT_JITCONFIG"));
    assert!(!RUNNER.contains("--jitconfig"));
}

#[test]
fn the_clean_up_knows_only_the_names_of_job_folders() {
    let name = folder_name(Uuid::nil(), 3);
    assert!(is_folder_name(&name));
    for other in [
        "",
        "home",
        "..",
        "x-1",
        "00000000000000000000000000000000-",
        "00000000000000000000000000000000-+1",
        "00000000000000000000000000000000-1/..",
    ] {
        assert!(!is_folder_name(other), "{other}");
    }
}

#[test]
fn the_profile_hides_the_people_and_the_daemon_and_permits_writes_only_where_the_job_works() {
    let text = profile(&walls()).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let hide = lines
        .iter()
        .position(|line| line.starts_with("(deny file-read*"))
        .unwrap();
    assert!(lines[hide].contains("(subpath \"/Users\")"));
    assert!(lines[hide].contains("anima-daemon"));
    let deny_writes = lines
        .iter()
        .position(|line| *line == "(deny file-write*)")
        .unwrap();
    let allow_writes = lines
        .iter()
        .position(|line| line.starts_with("(allow file-write*"))
        .unwrap();
    assert!(
        allow_writes > deny_writes,
        "the last rule that matches wins"
    );
    assert!(lines[allow_writes].contains("/private/var/anima-jobs/jobs/x-1"));
    assert!(lines[allow_writes].contains("/private/var/anima-jobs/home"));
    assert!(!lines[allow_writes].contains("/Users"));
    assert!(text.contains("(remote unix-socket (path-literal \"/private/var/run/docker.sock\"))"));
    assert!(text.contains("(deny network-outbound (remote ip \"localhost:*\"))"));
}

#[test]
fn a_path_that_could_end_a_string_of_the_profile_gives_no_profile() {
    for bad in ["/tmp/a\"b", "/tmp/a\\b", "/tmp/a\nb", "relative", "/"] {
        let mut walls = walls();
        walls.hidden.push(PathBuf::from(bad));
        assert!(profile(&walls).is_none(), "{bad:?}");
    }
}

#[test]
fn the_firewall_refuses_each_denied_range_and_the_hub_for_the_build_user_only() {
    let hub = IpAddr::V4(Ipv4Addr::new(203, 0, 113, 7));
    let text = anchor(450, &[hub]);
    for range in [
        "127.0.0.0/8",
        "10.0.0.0/8",
        "100.64.0.0/10",
        "fc00::/7",
        "203.0.113.7",
    ] {
        assert!(text.contains(range), "{range}");
    }
    assert!(text.contains("block return out quick proto { tcp udp }"));
    assert!(text.trim_end().ends_with("user 450"));
}
