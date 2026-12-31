//! The Docker check over the SSH link: which command it runs and what a refusal says (H351).

use sqlx::PgPool;

use super::verdict;
use crate::fleet::{
    checks::{
        config::CheckConfig,
        probe::{ProbeResult, Reach, observe_listing},
    },
    devices::{Distribution, OperatingSystem},
    ssh::tests::{Answer, Bench, Heard, bench, fixture::now, reaching},
};

const DOCKER_LIST: &str = "docker ps -a --no-trunc --format '{{json .}}'";
const SOCKET_TEST: &str = "test -S /var/run/docker.sock && test ! -w /var/run/docker.sock";
/// A line of `os/modules/inventory/containers.sh`.
const INVENTORY: &str = concat!(
    r#"{"id":"4f5c","names":"web","image":"nginx","state":"running","#,
    r#""status":"Up 3 hours (healthy)","ports":"","created":"","project":"p","service":"s","#,
    r#""dir":"/srv","files":"/srv/compose.yaml"}"#,
    "\n",
);

fn exiting(stdout: &str, status: u32) -> Answer {
    Answer::Exit {
        stdout: stdout.as_bytes().to_vec(),
        stderr: Vec::new(),
        status,
    }
}

async fn observe(bench: &Bench, config: &CheckConfig) -> ProbeResult {
    let policy = reaching();
    let reach = Reach {
        db: &bench.db,
        vault: &bench.vault,
        policy: &policy,
    };
    observe_listing(&reach, &bench.device, config, now()).await
}

fn web() -> CheckConfig {
    CheckConfig::Docker {
        container: "web".to_owned(),
        timeout_ms: 10_000,
    }
}

fn execs(bench: &Bench) -> Vec<String> {
    bench
        .server
        .heard()
        .into_iter()
        .filter_map(|heard| match heard {
            Heard::Exec(line) => Some(line),
            _ => None,
        })
        .collect()
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn chk_012_anima_os_reads_the_state_from_the_fixed_inventory(pool: PgPool) {
    let mut bench = bench(&pool, exiting(INVENTORY, 0)).await;
    bench.device.distribution = Distribution::new("anima");
    assert_eq!(verdict(&observe(&bench, &web()).await), ("up", None));
    let heard = execs(&bench);
    assert_eq!(heard.len(), 1);
    assert!(
        heard[0].contains("exec /run/current-system/sw/bin/anima-inventory containers ; fi;"),
        "{heard:?}"
    );
    assert!(heard[0].ends_with(DOCKER_LIST), "{heard:?}");
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn chk_012_a_restricted_socket_of_anima_os_is_named(pool: PgPool) {
    let mut bench = bench(&pool, Answer::RestrictedDocker).await;
    bench.device.distribution = Distribution::new("anima");
    assert_eq!(
        verdict(&observe(&bench, &web()).await),
        (
            "down",
            Some("the Anima OS Docker socket is restricted for the SSH account")
        )
    );
    assert_eq!(execs(&bench)[1..], [SOCKET_TEST]);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn chk_012_a_failure_of_an_open_engine_on_anima_os_stays_a_failed_command(pool: PgPool) {
    let mut bench = bench(&pool, exiting("", 1)).await;
    bench.device.distribution = Distribution::new("anima");
    assert_eq!(
        verdict(&observe(&bench, &web()).await),
        ("down", Some("the command exited with an error"))
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn chk_012_a_different_linux_runs_only_the_docker_list(pool: PgPool) {
    let bench = bench(&pool, Answer::RestrictedDocker).await;
    assert_eq!(
        verdict(&observe(&bench, &web()).await),
        ("down", Some("the command exited with an error"))
    );
    assert_eq!(execs(&bench), [DOCKER_LIST]);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn chk_012_a_mac_finds_the_docker_desktop_program(pool: PgPool) {
    let mut bench = bench(&pool, exiting("", 0)).await;
    bench.device.os = OperatingSystem::Macos;
    observe(&bench, &web()).await;
    let heard = execs(&bench);
    assert_eq!(heard.len(), 1);
    assert!(
        heard[0].contains("/Applications/Docker.app/Contents/Resources/bin"),
        "{heard:?}"
    );
    assert!(heard[0].ends_with(DOCKER_LIST), "{heard:?}");
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../../tests/fixtures", scripts("devices"))
)]
async fn chk_012_a_failed_unit_read_on_anima_os_asks_nothing_about_docker(pool: PgPool) {
    let mut bench = bench(&pool, exiting("", 1)).await;
    bench.device.distribution = Distribution::new("anima");
    let unit = CheckConfig::Systemd {
        unit: "nginx.service".to_owned(),
        timeout_ms: 10_000,
    };
    observe(&bench, &unit).await;
    assert_eq!(execs(&bench).len(), 1);
}
