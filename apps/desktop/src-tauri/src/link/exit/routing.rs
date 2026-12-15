//! Only the fixed adapter and its built-in profile run with OS authorization.
use super::{Child, Command, Duration, LinkError, Stdio};

const SCRIPT: &str = include_str!("../../../../../../deploy/exits/route.sh");
const PROFILE: &str = include_str!("../../../../../../deploy/exits/tun.json");

async fn routed() -> bool {
    let mut inspect = if cfg!(target_os = "macos") {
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

pub(super) async fn start(proxy: &mut Child) -> Result<Child, LinkError> {
    let pid = proxy.id().ok_or(LinkError::Failed)?;
    if routed().await {
        return Err(LinkError::Busy);
    }
    let script = format!("proxy={pid}\n{}", SCRIPT.replace("@PROFILE@", PROFILE));
    let mut command = if cfg!(target_os = "macos") {
        let mut mac = Command::new("/usr/bin/osascript");
        mac.args([
            "-e",
            "on run argv\ndo shell script (item 1 of argv) with administrator privileges\nend run",
        ]);
        mac
    } else if cfg!(target_os = "linux") {
        let mut linux = Command::new("/usr/bin/pkexec");
        linux.args(["/bin/sh", "-c"]);
        linux
    } else {
        return Err(LinkError::Failed);
    };
    let mut child = command
        .arg(script)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| LinkError::Failed)?;
    loop {
        tokio::time::sleep(Duration::from_millis(400)).await;
        if child.try_wait().map_err(|_| LinkError::Failed)?.is_some()
            || proxy.try_wait().map_err(|_| LinkError::Failed)?.is_some()
        {
            return Err(LinkError::Failed);
        }
        if routed().await {
            return Ok(child);
        }
    }
}
