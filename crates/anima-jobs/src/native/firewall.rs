//! The network rule of the build user (PRO-064): the rules of one anchor of the firewall of macOS
//! (`pf`) refuse each packet of a socket of the build user to a denied range or to an address of
//! the hub. The program loads them at its start and again when the hub has other addresses or the
//! rules are gone, and sets the firewall on when it is off.

use std::{
    fs::{self, OpenOptions},
    io::Write as _,
    net::IpAddr,
    os::unix::fs::OpenOptionsExt as _,
    path::Path,
    process::Stdio,
    time::Duration,
};

use daemon_core::work::native::{ANCHOR, ROOT, anchor};
use tokio::process::Command;

use super::Context;

const PFCTL: &str = "/sbin/pfctl";

/// The file of the rules, in the folder of the program that only root can write.
const RULES: &str = "anchor.conf";

/// The longest run of `pfctl`.
const PFCTL_WAIT: Duration = Duration::from_secs(30);

/// The line of `pfctl -s info` when the firewall is on.
const ENABLED: &str = "Status: Enabled";

/// The start of the one rule of the anchor, as `pfctl -s rules` shows it.
const RULE: &str = "block return out quick";

/// The standard output of `pfctl` with `arguments`; `None` when it failed.
async fn pfctl(arguments: &[&str]) -> Option<String> {
    let mut command = Command::new(PFCTL);
    command
        .args(arguments)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    let output = tokio::time::timeout(PFCTL_WAIT, command.output())
        .await
        .ok()?
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

fn write_rules(text: &str) -> std::io::Result<()> {
    let path = Path::new(ROOT).join(RULES);
    if let Err(error) = fs::remove_file(&path)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        return Err(error);
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

/// Loads the rules for the build user `uid` and the addresses `hub`, and sets the firewall on when
/// it is off. True when each step succeeded.
pub async fn load(uid: u32, hub: &[IpAddr]) -> bool {
    if write_rules(&anchor(uid, hub)).is_err() {
        return false;
    }
    let rules = Path::new(ROOT).join(RULES);
    let Some(rules) = rules.to_str() else {
        return false;
    };
    if pfctl(&["-a", ANCHOR, "-f", rules]).await.is_none() {
        return false;
    }
    is_on().await || pfctl(&["-E"]).await.is_some()
}

async fn is_on() -> bool {
    pfctl(&["-s", "info"])
        .await
        .is_some_and(|text| text.lines().any(|line| line.starts_with(ENABLED)))
}

/// Whether the firewall is on and the anchor holds its rule.
pub async fn in_force() -> bool {
    is_on().await
        && pfctl(&["-a", ANCHOR, "-s", "rules"])
            .await
            .is_some_and(|text| text.contains(RULE))
}

/// Whether the rule is in force with the addresses `hub`; loads it first when the hub has other
/// addresses or the rule is not in force.
pub async fn in_force_for(context: &Context, hub: &[IpAddr]) -> bool {
    let mut addresses = hub.to_vec();
    addresses.sort_unstable();
    addresses.dedup();
    let mut loaded = context.loaded.lock().await;
    if loaded.as_ref() != Some(&addresses) || !in_force().await {
        *loaded = None;
        if !load(context.user.uid, &addresses).await {
            return false;
        }
        *loaded = Some(addresses);
    }
    in_force().await
}
