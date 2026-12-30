//! What the device of the benchmark prints, one JSON line for each thing, in the form of the hub's `--format`.

use std::fmt::Write as _;

use serde_json::{Value, json};

pub const CONTAINERS: usize = 60;
pub const IMAGES: usize = 200;
pub const VOLUMES: usize = 200;

fn image(i: usize) -> String {
    format!("registry.example.test/project-{}/service-{}", i / 5, i % 5)
}

fn lines(values: impl Iterator<Item = Value>) -> String {
    let mut lines = String::new();
    for value in values {
        writeln!(lines, "{value}").unwrap();
    }
    lines
}

/// `docker ps`: 60 containers in 12 Compose projects.
pub fn containers() -> String {
    lines((0..CONTAINERS).map(|i| {
        let project = i / 5;
        json!({
            "id": format!("{i:064x}"), "names": format!("project-{project}-service-{}-1", i % 5),
            "image": format!("{}:1.{i}.0", image(i)),
            "state": if i % 9 == 0 { "exited" } else { "running" },
            "status": if i % 9 == 0 { "Exited (0) 3 days ago" } else { "Up 3 weeks (healthy)" },
            "ports": format!("0.0.0.0:{0}->8080/tcp, [::]:{0}->8080/tcp", 20_000 + i),
            "created": "2026-11-18 10:00:00 +0000 UTC", "project": format!("project-{project}"),
            "service": format!("service-{}", i % 5), "dir": format!("/srv/project-{project}"),
            "files": format!("/srv/project-{project}/compose.yaml"),
        })
    }))
}

/// `docker system df` and `docker ps`: the 60 containers run the first 60 of 200 images and mount two of 200 volumes each.
pub fn storage() -> String {
    let images = (0..IMAGES).map(|i| {
        json!({
            "kind": "image", "id": format!("sha256:{:064x}", i + 1_000_000), "repository": image(i),
            "tag": format!("1.{i}.0"), "size": "412MB", "shared": "77.8MB", "unique": "334.2MB",
            "count": if i < CONTAINERS { "1" } else { "0" }, "created": "2026-11-18 10:00:00 +0000 UTC",
        })
    });
    let volumes = (0..VOLUMES).map(|i| {
        json!({
            "kind": "volume", "name": format!("project-{}_data-{i}", i / 10), "driver": "local", "size": "1.2GB",
            "count": if i < 2 * CONTAINERS { "1" } else { "0" },
        })
    });
    let usage = ["Images", "Containers", "Local Volumes", "Build Cache"].map(|kind| {
        json!({ "kind": "usage", "type": kind, "total": "200", "active": "60", "size": "82.4GB", "reclaimable": "57.6GB (70%)" })
    });
    let users = (0..CONTAINERS).map(|i| {
        let volume = |n: usize| format!("project-{}_data-{n}", n / 10);
        json!({
            "kind": "container", "id": format!("{i:064x}"), "names": format!("project-{}-service-{}-1", i / 5, i % 5),
            "image": format!("{}:1.{i}.0", image(i)), "mounts": format!("{},{}", volume(2 * i), volume(2 * i + 1)),
            "networks": format!("project-{}_default", i / 5),
        })
    });
    lines(images.chain(volumes).chain(usage).chain(users))
}
