//! The built gateway against real servers in containers (RA-076): xrdp, `TigerVNC`, x11vnc and
//! wayvnc, which `tests/lab/lab.sh` builds and starts, and a slow link between the gateway and a
//! server.
//!
//! A test that needs the servers returns at once unless `ANIMA_GATEWAY_LAB` is set, so the
//! gates skip it; the workflow `gateway-lab` sets it. The tests of the slow link itself need no
//! server and always run. The servers are shared, so the tests of the lab run one at a time
//! (`lab.sh test`, `--test-threads 1`).
//!
//! Each measured number is printed and, when `ANIMA_GATEWAY_LAB_RESULTS` names a file, added to
//! it as one line of JSON.

mod bench;
mod desktop;
mod dragging;
mod gateway;
mod held_keys;
mod hub;
mod inside;
mod measure;
mod security;
mod servers;
mod shaping;
mod slow_link;

use std::io::Write as _;

/// Whether the servers of the lab are up. When they are not, the test says that it was skipped.
fn is_up() -> bool {
    let up = std::env::var_os("ANIMA_GATEWAY_LAB").is_some();
    if !up {
        eprintln!("skipped: the lab is not up (set ANIMA_GATEWAY_LAB after `tests/lab/lab.sh up`)");
    }
    up
}

/// Keeps one result of the lab: `check` names it, `fields` are JSON members (`"name":value`).
fn record(check: &str, fields: &[String]) {
    let line = format!("{{\"check\":\"{check}\",{}}}", fields.join(","));
    println!("lab result: {line}");
    let Some(path) = std::env::var_os("ANIMA_GATEWAY_LAB_RESULTS") else {
        return;
    };
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("the file of results opens");
    writeln!(file, "{line}").expect("the result is written");
}

/// One JSON member with a text value; the text holds no quote or backslash.
fn text(name: &str, value: &str) -> String {
    assert!(!value.contains(['"', '\\']), "a plain text: {value}");
    format!("\"{name}\":\"{value}\"")
}

/// One JSON member with a number or a boolean.
fn number(name: &str, value: impl std::fmt::Display) -> String {
    format!("\"{name}\":{value}")
}
