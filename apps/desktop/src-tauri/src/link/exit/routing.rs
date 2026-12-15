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

// Re-serialize only parsed numbers and IP literals into the privileged heredoc.
fn network(input: &str) -> Result<String, LinkError> {
    let (host, mask) = input
        .split_once('/')
        .map_or((input, None), |(ip, bits)| (ip, Some(bits)));
    let ip: std::net::IpAddr = host.parse().map_err(|_| LinkError::Failed)?;
    let max = if ip.is_ipv4() { 32u8 } else { 128u8 };
    let prefix = mask
        .map(str::parse::<u8>)
        .transpose()
        .map_err(|_| LinkError::Failed)?
        .unwrap_or(max);
    if prefix == 0 || prefix > max {
        return Err(LinkError::Failed);
    }
    Ok(format!("{ip}/{prefix}"))
}

pub(super) fn profile(port: u16, bypass: &[String]) -> Result<String, LinkError> {
    if bypass.len() > 32 {
        return Err(LinkError::Failed);
    }
    let mut config: serde_json::Value =
        serde_json::from_str(PROFILE).map_err(|_| LinkError::Failed)?;
    config["outbounds"][0]["server_port"] = port.into();
    if !bypass.is_empty() {
        let ranges = bypass
            .iter()
            .map(|text| network(text))
            .collect::<Result<Vec<_>, _>>()?;
        let rules = config["route"]["rules"]
            .as_array_mut()
            .ok_or(LinkError::Failed)?;
        rules.push(serde_json::json!({"ip_cidr":ranges,"action":"route","outbound":"transport"}));
    }
    Ok(config.to_string())
}

pub(super) async fn start(proxy: &mut Child, profile: &str) -> Result<Child, LinkError> {
    let pid = proxy.id().ok_or(LinkError::Failed)?;
    if routed().await {
        return Err(LinkError::Busy);
    }
    let script = format!("proxy={pid}\n{}", SCRIPT.replace("@PROFILE@", profile));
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

#[cfg(test)]
mod tests {
    use super::profile;

    #[test]
    fn bypass_has_no_shell_input_and_keeps_dns_first() {
        for invalid in [
            "1.2.3.4\nPROFILE\nid",
            "0.0.0.0/0",
            "::/129",
            "host.test",
            "::/0",
        ] {
            assert!(profile(11001, &[invalid.to_owned()]).is_err());
        }
        let text = profile(11001, &["192.168.1.0/24".into(), "2001:db8::1".into()]).unwrap();
        let json: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(json["outbounds"][0]["server_port"], 11001);
        assert_eq!(json["route"]["rules"][1]["action"], "hijack-dns");
        assert_eq!(json["route"]["rules"][2]["ip_cidr"][1], "2001:db8::1/128");
        assert_eq!(json["route"]["final"], "exit");
    }
}
