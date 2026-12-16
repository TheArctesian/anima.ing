use super::Command;

pub(super) async fn routed() -> bool {
    let mut inspect = if cfg!(windows) {
        Command::new("ipconfig.exe")
    } else if cfg!(target_os = "macos") {
        Command::new("/sbin/ifconfig")
    } else {
        let mut ip = Command::new("ip");
        ip.args(["-o", "addr", "show"]);
        ip
    };
    inspect.output().await.is_ok_and(|output| {
        output.status.success()
            && String::from_utf8_lossy(&output.stdout)
                .split_whitespace()
                .any(|address| matches!(address, "172.31.255.1" | "172.31.255.1/30"))
    })
}

// Treat a hidden or unavailable SSID as unknown. Never persist it.
pub(super) async fn wifi() -> Option<String> {
    let mut cmd = if cfg!(windows) {
        let mut netsh = Command::new("netsh.exe");
        netsh.args(["wlan", "show", "interfaces"]);
        netsh
    } else if cfg!(target_os = "macos") {
        let mut mac = Command::new("/usr/sbin/networksetup");
        mac.args(["-getairportnetwork", "en0"]);
        mac
    } else {
        let mut linux = Command::new("/usr/bin/nmcli");
        linux.args([
            "-t",
            "--escape",
            "no",
            "-f",
            "ACTIVE,SSID",
            "dev",
            "wifi",
            "list",
            "--rescan",
            "no",
        ]);
        linux.env("LC_ALL", "C");
        linux
    };
    let out = super::timeout(
        super::Duration::from_secs(3),
        cmd.kill_on_drop(true).output(),
    )
    .await
    .ok()?
    .ok()?;
    let data = String::from_utf8(out.stdout).ok()?;
    let name = data.lines().find_map(|l| {
        l.strip_prefix("Current Wi-Fi Network: ")
            .or_else(|| l.strip_prefix("yes:"))
            .or_else(|| {
                l.trim_start()
                    .strip_prefix("SSID ")
                    .and_then(|s| s.split_once(':'))
                    .map(|(_, v)| v.trim())
            })
    })?;
    (!name.is_empty() && name != "<redacted>").then(|| name.to_owned())
}
