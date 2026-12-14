use super::{
    Error, Result,
    command::{run, unit_state},
};
use serde_json::{Value, json};
use zeroize::Zeroizing;

mod profile;

/// `NetworkManager` reads its system profiles here (a bind mount of the persistent folder).
const PROFILES: &str = "/etc/NetworkManager/system-connections";

pub fn fields(line: &str) -> Vec<String> {
    let mut fields = vec![String::new()];
    let mut escaped = false;
    for letter in line.chars() {
        if escaped {
            fields.last_mut().expect("one field").push(letter);
            escaped = false;
        } else if letter == '\\' {
            escaped = true;
        } else if letter == ':' {
            fields.push(String::new());
        } else {
            fields.last_mut().expect("one field").push(letter);
        }
    }
    fields
}

fn rows(text: &str, names: &[&str]) -> Value {
    Value::Array(
        text.lines()
            .map(|line| {
                Value::Object(
                    names
                        .iter()
                        .zip(fields(line))
                        .map(|(key, value)| ((*key).to_owned(), Value::String(value)))
                        .collect(),
                )
            })
            .collect(),
    )
}

async fn scan() -> Result<Value> {
    Ok(rows(
        &run(
            "nmcli",
            &[
                "-t",
                "-f",
                "DEVICE,BSSID,SSID,SIGNAL,SECURITY",
                "device",
                "wifi",
                "list",
                "--rescan",
                "yes",
            ],
            None,
            25,
        )
        .await?,
        &["device", "bssid", "ssid", "signal", "security"],
    ))
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Connection {
    device: String,
    bssid: String,
    #[serde(default)]
    password: String,
}

async fn connect(args: Value) -> Result<Value> {
    let connection: Connection = serde_json::from_value(args)?;
    let password = Zeroizing::new(connection.password);
    if password.len() > 256 || password.contains(['\n', '\r']) {
        return Err(Error::Refused("Invalid network password."));
    }
    let networks = scan().await?;
    let Some(network) = networks.as_array().and_then(|rows| {
        rows.iter()
            .find(|row| row["device"] == connection.device && row["bssid"] == connection.bssid)
    }) else {
        return Err(Error::Refused(
            "That network is no longer available. Scan again.",
        ));
    };
    let ssid = network["ssid"].as_str().unwrap_or_default().to_owned();
    let security = network["security"].as_str().unwrap_or_default();
    // nmcli reuses a saved profile of the network, with the password of an earlier attempt, and
    // keeps the profile of an attempt that failed: each attempt starts from no saved profile.
    let key_management = profile::KeyManagement::of(security);
    let open = security.is_empty() || security == "--";
    if key_management.is_none() && !open {
        return Err(Error::Refused(
            "This network needs enterprise or WEP settings, which this page does not offer.",
        ));
    }
    if key_management
        .as_ref()
        .is_some_and(|key| !key.accepts(&password))
    {
        return Err(Error::Refused("A WPA password has 8 to 63 characters."));
    }
    forget(&ssid).await?;
    let connected = match key_management {
        None => {
            run(
                "nmcli",
                &[
                    "--wait",
                    "35",
                    "device",
                    "wifi",
                    "connect",
                    &connection.bssid,
                    "ifname",
                    &connection.device,
                ],
                None,
                40,
            )
            .await
        }
        Some(key_management) => {
            join_secured(&connection.device, &ssid, &key_management, &password).await
        }
    };
    if let Err(error) = connected {
        forget(&ssid).await?;
        return Err(error);
    }
    status().await
}

/// Saves the profile of a secured network with its password, then connects it.
async fn join_secured(
    device: &str,
    ssid: &str,
    key_management: &profile::KeyManagement,
    password: &str,
) -> Result<String> {
    use std::{io::Write as _, os::unix::fs::OpenOptionsExt as _};
    if ssid.is_empty() {
        return Err(Error::Refused(
            "Use advanced settings for a hidden network.",
        ));
    }
    let uuid = uuid::Uuid::now_v7().to_string();
    let path = format!("{PROFILES}/anima-{uuid}.nmconnection");
    let text = profile::keyfile(
        &uuid,
        &profile::Network { device, ssid },
        key_management,
        password,
    );
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)
        .and_then(|mut file| {
            file.write_all(text.as_bytes())?;
            file.sync_all()
        })?;
    if let Err(error) = run("nmcli", &["connection", "load", &path], None, 15).await {
        let _ = std::fs::remove_file(&path);
        return Err(error);
    }
    run(
        "nmcli",
        &["--wait", "35", "connection", "up", "uuid", &uuid],
        None,
        40,
    )
    .await
}

/// Deletes the saved Wi-Fi profiles of a network that are not in use.
async fn forget(ssid: &str) -> Result<()> {
    if ssid.is_empty() {
        return Ok(());
    }
    let profiles = run(
        "nmcli",
        &["-t", "-f", "UUID,TYPE,ACTIVE", "connection", "show"],
        None,
        10,
    )
    .await?;
    for uuid in idle_wifi_profiles(&profiles) {
        let saved = run(
            "nmcli",
            &[
                "-t",
                "-f",
                "802-11-wireless.ssid",
                "connection",
                "show",
                "uuid",
                &uuid,
            ],
            None,
            10,
        )
        .await?;
        if saved_ssid(&saved) == ssid {
            run("nmcli", &["connection", "delete", "uuid", &uuid], None, 15).await?;
        }
    }
    Ok(())
}

fn idle_wifi_profiles(profiles: &str) -> Vec<String> {
    profiles
        .lines()
        .map(fields)
        .filter(|row| row.len() == 3 && row[1] == "802-11-wireless" && row[2] == "no")
        .map(|mut row| row.swap_remove(0))
        .collect()
}

fn saved_ssid(saved: &str) -> String {
    saved
        .split_once(':')
        .map_or_default(|(_, value)| value.to_owned())
}

async fn status() -> Result<Value> {
    let disk = nix::sys::statvfs::statvfs("/persist")
        .map_err(|_| Error::Refused("Persistent storage is unavailable."))?;
    let devices = run(
        "nmcli",
        &["-t", "-f", "DEVICE,TYPE,STATE,CONNECTION", "device"],
        None,
        10,
    )
    .await?;
    let drives: Value = serde_json::from_str(
        &run(
            "lsblk",
            &["-J", "-b", "-o", "NAME,MODEL,SIZE,TYPE,MOUNTPOINTS"],
            None,
            10,
        )
        .await?,
    )?;
    Ok(
        json!({"hostname":std::fs::read_to_string("/proc/sys/kernel/hostname")?.trim(),
        "devices": rows(&devices, &["device","type","state","connection"]),
        "storage":{"used":disk.blocks().saturating_sub(disk.blocks_free())*disk.fragment_size(),"total":disk.blocks()*disk.fragment_size(),"available":disk.blocks_available()*disk.fragment_size()},
        "drives":drives["blockdevices"],"enrolled":std::path::Path::new("/var/lib/anima-daemon/daemon.json").exists(),
        "daemon":unit_state("anima-daemon").await,"supplicant":unit_state("wpa_supplicant").await,
        "radio":run("nmcli", &["radio","wifi"], None, 10).await?,
        "network":run("nmcli", &["-t","-f","STATE,CONNECTIVITY","general"], None, 10).await?}),
    )
}

pub async fn dispatch(operation: &str, args: Value) -> Result<Value> {
    match operation {
        "status" => status().await,
        "scan" => scan().await,
        "radio-on" => {
            run("nmcli", &["radio", "wifi", "on"], None, 10).await?;
            status().await
        }
        "connect" => connect(args).await,
        _ => Err(Error::Refused("Unsupported network operation.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn network_scan_preserves_adapter_bssid_and_escaped_ssid() {
        let scan = rows(
            r"wlp1s0:AA\:BB\:CC\:DD\:EE\:FF:Home\: Office:80:WPA2",
            &["device", "bssid", "ssid", "signal", "security"],
        );
        assert_eq!(
            scan,
            json!([{"device":"wlp1s0","bssid":"AA:BB:CC:DD:EE:FF",
            "ssid":"Home: Office","signal":"80","security":"WPA2"}])
        );
    }

    #[test]
    fn only_saved_wifi_profiles_that_are_not_in_use_are_forgotten() {
        let profiles =
            "1111:802-11-wireless:no\n2222:802-11-wireless:yes\n3333:802-3-ethernet:no\n";
        assert_eq!(idle_wifi_profiles(profiles), vec!["1111".to_owned()]);
        assert_eq!(
            saved_ssid("802-11-wireless.ssid:Home: Office"),
            "Home: Office"
        );
    }
}
