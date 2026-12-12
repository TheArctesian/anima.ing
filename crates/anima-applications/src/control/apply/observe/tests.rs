use std::{env, process::Command};

use super::{CUTOVER_FIELDS, INSPECT_FIELDS, ProjectContainer, is_lower_hex};

#[test]
#[ignore = "requires an explicitly selected disposable Docker container without a healthcheck"]
fn docker_inspection_without_health_is_an_observation() {
    let id =
        env::var("ANIMA_H90_DISPOSABLE_CONTAINER").expect("select the exact fixture container");
    assert!(is_lower_hex(&id, 64));
    let output = Command::new("/usr/bin/docker")
        .env_clear()
        .args([
            "--host",
            "unix:///run/docker.sock",
            "container",
            "inspect",
            "--format",
            &format!("{INSPECT_FIELDS}{CUTOVER_FIELDS}}}"),
            "--",
            &id,
        ])
        .output()
        .expect("inspect the fixture container");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let observation: ProjectContainer =
        serde_json::from_slice(&output.stdout).expect("inspect produced a valid observation");
    assert_eq!(observation.id, id);
    assert!(observation.health.is_none());
}
