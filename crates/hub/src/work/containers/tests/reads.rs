//! The two reads against the test SSH server (HOST-001, CHK-012).

use sqlx::PgPool;

use super::{ID, LISTED, SECRET, device, execs, exiting, policy, reach};
use crate::{
    fleet::{credentials, ssh::LinkError, ssh::tests::Answer},
    work::containers::{ContainerId, Error, LineCount, Tail, list, log},
};

fn tail(lines: Option<i32>) -> Tail {
    Tail {
        container: ContainerId::parse(ID).unwrap(),
        lines: LineCount::new(lines).unwrap(),
    }
}

fn now() -> chrono::DateTime<chrono::Utc> {
    crate::fleet::ssh::tests::fixture::now()
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn host_001_the_list_runs_one_fixed_read_only_docker_command(pool: PgPool) {
    let bench = device(&pool, exiting(LISTED, 0)).await;
    let policy = policy();
    let containers = list(reach(&bench, &policy), bench.device.id, now())
        .await
        .unwrap();
    assert_eq!(containers.len(), 2);
    assert_eq!(containers[0].name, "dawarich_app");
    let heard = execs(&bench);
    assert_eq!(heard.len(), 1);
    assert_eq!(
        heard[0],
        concat!(
            r#"docker ps -a --no-trunc --format '{"id":{{json .ID}},"names":{{json .Names}},"#,
            r#""image":{{json .Image}},"state":{{json .State}},"status":{{json .Status}},"#,
            r#""ports":{{json .Ports}},"created":{{json .CreatedAt}},"#,
            r#""project":{{json (.Label "com.docker.compose.project")}},"#,
            r#""service":{{json (.Label "com.docker.compose.service")}},"#,
            r#""dir":{{json (.Label "com.docker.compose.project.working_dir")}},"#,
            r#""files":{{json (.Label "com.docker.compose.project.config_files")}},"#,
            r#""waits":{{json (.Label "com.docker.compose.depends_on")}}}'"#,
        )
    );
    assert!(!heard[0].contains(".Labels"), "{heard:?}");
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn host_001_the_log_command_holds_only_the_digits_and_the_number(pool: PgPool) {
    let text = format!("2026-11-18T18:00:00Z {SECRET}\n");
    let bench = device(&pool, exiting(&text, 0)).await;
    let policy = policy();
    let read = log(
        reach(&bench, &policy),
        bench.device.id,
        &tail(Some(50)),
        now(),
    )
    .await
    .unwrap();
    assert_eq!(read.lines.len(), 1);
    assert_eq!(read.lines[0].text, SECRET);
    assert_eq!(
        execs(&bench),
        [format!("docker logs --timestamps --tail 50 {ID} 2>&1")]
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn host_001_a_device_with_no_ssh_credential_has_no_list_and_hears_no_command(pool: PgPool) {
    let bench = device(&pool, exiting(LISTED, 0)).await;
    let mut conn = pool.acquire().await.unwrap();
    assert!(
        credentials::clear_ssh(&mut conn, bench.device.id)
            .await
            .unwrap()
    );
    let policy = policy();
    let refused = list(reach(&bench, &policy), bench.device.id, now()).await;
    assert!(matches!(refused, Err(Error::Link(LinkError::NoCredential))));
    assert_eq!(execs(&bench), [] as [String; 0]);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn host_001_an_unknown_device_is_not_found_and_nothing_connects(pool: PgPool) {
    let bench = device(&pool, Answer::Echo).await;
    let policy = policy();
    let unknown = "0190a000-0000-7000-8002-0000000000ff".parse().unwrap();
    let refused = list(reach(&bench, &policy), unknown, now()).await;
    assert!(matches!(refused, Err(Error::NotFound(id)) if id == unknown));
    assert_eq!(bench.server.connections(), 0);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn log_007_no_error_of_a_failed_read_holds_text_of_the_device(pool: PgPool) {
    let bench = device(&pool, exiting(SECRET, 1)).await;
    let policy = policy();
    let listed = list(reach(&bench, &policy), bench.device.id, now())
        .await
        .unwrap_err();
    let logged = log(reach(&bench, &policy), bench.device.id, &tail(None), now())
        .await
        .unwrap_err();
    for error in [listed, logged] {
        assert!(matches!(error, Error::DockerFailed), "{error:?}");
        for text in [error.to_string(), format!("{error:?}")] {
            assert!(!text.contains("hunter2"), "{text}");
        }
    }
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn host_001_a_mac_keeps_its_path_before_the_desktop_cli(pool: PgPool) {
    let mut bench = device(&pool, exiting(LISTED, 0)).await;
    bench.device.os = crate::fleet::devices::OperatingSystem::Macos;
    let policy = policy();
    let (rows, _) = super::super::list_with_target(reach(&bench, &policy), &bench.device, now())
        .await
        .unwrap();
    assert_eq!(rows.len(), 2);
    let heard = execs(&bench);
    assert_eq!(heard.len(), 1);
    assert!(heard[0].starts_with(
        r#"export PATH="$PATH:/Applications/Docker.app/Contents/Resources/bin:$HOME/.docker/bin"; docker ps "#
    ));
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn host_001_anima_os_checks_socket_access_only_after_a_failed_read(pool: PgPool) {
    let mut bench = device(&pool, exiting("", 1)).await;
    bench.device.distribution = crate::fleet::devices::Distribution::new("anima");
    let policy = policy();
    let result = super::super::list_with_target(reach(&bench, &policy), &bench.device, now()).await;
    assert!(matches!(result, Err(Error::DockerFailed)));
    let heard = execs(&bench);
    assert_eq!(heard.len(), 2);
    assert_eq!(
        heard[1],
        "test -S /var/run/docker.sock && test ! -w /var/run/docker.sock"
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn h348_appliance_readers_match_the_fixed_ssh_queries(pool: PgPool) {
    use super::super::{LIST_LIMIT, docker, run, storage, updates};
    let mut bench = device(&pool, exiting(LISTED, 0)).await;
    bench.device.distribution = crate::fleet::devices::Distribution::new("anima");
    let policy = policy();
    let read = |kind| docker::inventory(&bench.device, kind);
    for (name, command) in [
        ("containers", docker::list_command(read("containers"))),
        ("storage", storage::storage_command(read("storage"))),
        ("networks", storage::networks_command(read("networks"))),
        ("updates", updates::command(read("updates"))),
    ] {
        run(
            reach(&bench, &policy),
            &bench.device,
            &command,
            (LIST_LIMIT, now()),
        )
        .await
        .unwrap();
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../os/modules/inventory")
            .join(format!("{name}.sh"));
        let fixed = std::fs::read_to_string(path).unwrap();
        let commands = execs(&bench);
        let line = commands.last().unwrap();
        assert!(line.contains("test ! -w /var/run/docker.sock"));
        assert!(line.contains("docker context show"));
        assert!(line.ends_with(&format!(
            "exec /run/current-system/sw/bin/anima-inventory {name} ; fi; {}",
            fixed.trim()
        )));
    }
}
