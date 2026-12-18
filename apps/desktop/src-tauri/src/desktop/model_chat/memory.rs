//! Optional snapshot for the local picker. Never forward it to a runtime or hub.

use serde_json::{Value, json};

pub(super) async fn inventory(rows: Vec<Value>) -> Value {
    let available = if rows.iter().any(|row| row["loaded"] == false) {
        available_ram().await
    } else {
        None
    };
    json!({"data": rows, "availableRamBytes": available})
}

#[cfg(target_os = "linux")]
async fn available_ram() -> Option<u64> {
    let bytes = tokio::fs::read("/proc/meminfo").await.ok()?;
    let memory = daemon_core::readings::linux::memory(&bytes)?;
    memory.total_bytes.checked_sub(memory.used_bytes)
}

#[cfg(target_os = "macos")]
async fn available_ram() -> Option<u64> {
    async fn read(path: &str, args: &[&str]) -> Option<Vec<u8>> {
        let output = tokio::time::timeout(
            std::time::Duration::from_secs(1),
            tokio::process::Command::new(path)
                .args(args)
                .env_clear()
                .kill_on_drop(true)
                .output(),
        )
        .await
        .ok()?
        .ok()?;
        output.status.success().then_some(output.stdout)
    }
    let (size, pages) = tokio::join!(
        read("/usr/sbin/sysctl", &["-n", "hw.memsize"]),
        read("/usr/bin/vm_stat", &[]),
    );
    let total = daemon_core::hardware::parse::sysctl_number(&size?)?;
    let used = daemon_core::readings::macos::memory_used_bytes(&pages?, None)?;
    total.checked_sub(used)
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
async fn available_ram() -> Option<u64> {
    None
}
