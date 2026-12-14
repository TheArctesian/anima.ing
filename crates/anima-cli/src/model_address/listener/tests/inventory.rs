//! Private model address file for the authenticated streaming test.
use super::*;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};

#[cfg(target_os = "macos")]
pub(super) fn runtime_name(copy: Uuid) -> String {
    copy.to_string()
}

#[cfg(target_os = "linux")]
pub(super) fn runtime_name(copy: Uuid) -> String {
    format!("local:qwen:{}", copy.simple())
}

#[cfg(target_os = "macos")]
fn entry(fixture: &RouteFixture, port: u16) -> Value {
    let pid = std::process::id();
    let ps = std::process::Command::new("/bin/ps")
        .args(["-p", &pid.to_string(), "-o", "lstart="])
        .output()
        .unwrap();
    let started = String::from_utf8(ps.stdout).unwrap();
    json!({"server":fixture.runtime,"runtime":"llama_server","port":port,"key":RUNTIME_KEY,
           "tree":{"processes":[{"pid":pid,"started":started.trim()}]},
           "copies":[{"copy":fixture.copy,"load":"ready"}]})
}

#[cfg(target_os = "linux")]
fn entry(fixture: &RouteFixture, port: u16) -> Value {
    let text = std::fs::read_to_string("/proc/self/cgroup").unwrap();
    let group = text
        .lines()
        .find_map(|line| line.strip_prefix("0::/"))
        .unwrap();
    json!({"server":fixture.runtime,"runtime":"magnitude","modelId":runtime_name(fixture.copy),
           "port":port,"key":RUNTIME_KEY,"tree":{"cgroup":PathBuf::from("/sys/fs/cgroup").join(group)},
           "copies":[{"copy":fixture.copy,"load":"ready"}]})
}

pub(super) fn write_inventory(path: &std::path::Path, fixture: &RouteFixture, port: u16) {
    use std::io::Write as _;

    std::fs::DirBuilder::new().mode(0o700).create(path).unwrap();
    let data = json!({ "version": 1, "device": fixture.device, "written": "2026-12-04T00:00:00Z", "servers": [entry(fixture,port)] });
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path.join("servers.json"))
        .unwrap();
    file.write_all(data.to_string().as_bytes()).unwrap();
}
