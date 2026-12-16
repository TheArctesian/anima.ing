//! Live pressure gates for a worker with dedicated or unified memory.
#[cfg(any(target_os = "macos", all(target_os = "linux", target_arch = "x86_64")))]
use super::GIB;
#[cfg(target_os = "macos")]
use tokio::time::timeout;
#[cfg(target_os = "macos")]
const SHORT: std::time::Duration = std::time::Duration::from_secs(2);
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub(super) async fn memory() -> Option<(u64, u64)> {
    if super::super::available()? < 2 * GIB {
        return None;
    }
    // The worker cannot pin a CUDA ordinal. Never estimate one board and lend another.
    let cards = crate::model::magnitude::cards().await?;
    let &[card] = cards.as_slice() else {
        return None;
    };
    Some(card)
}

#[cfg(target_os = "macos")]
pub(super) async fn memory() -> Option<(u64, u64)> {
    async fn read(path: &str, args: &[&str]) -> Option<String> {
        let out = timeout(
            SHORT,
            tokio::process::Command::new(path)
                .args(args)
                .env_clear()
                .kill_on_drop(true)
                .output(),
        )
        .await
        .ok()?
        .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
    }
    let sys = "/usr/sbin/sysctl";
    if !read("/usr/bin/pmset", &["-g", "batt"])
        .await?
        .contains("AC Power")
    {
        return None;
    }
    let total: u64 = read(sys, &["-n", "hw.memsize"]).await?.parse().ok()?;
    match read(sys, &["-n", "kern.memorystatus_vm_pressure_level"])
        .await?
        .as_str()
    {
        "1" => {}
        "2" => return Some((total, GIB * 3 / 4)),
        _ => return None,
    }
    let status = read("/usr/bin/memory_pressure", &["-Q"]).await?;
    let pct: u64 = status
        .split_whitespace()
        .last()?
        .trim_end_matches('%')
        .parse()
        .ok()?;
    Some((total, total / 100 * pct.min(100)))
}

#[cfg(not(any(target_os = "macos", all(target_os = "linux", target_arch = "x86_64"))))]
pub(super) async fn memory() -> Option<(u64, u64)> {
    None
}
