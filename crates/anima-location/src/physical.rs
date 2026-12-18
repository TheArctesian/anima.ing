//! D18-ATLAS-RESOLVE. A gateway match is evidence, never proof of location.
//! Only collect with consent. Keep the scope private and unique per hub.
mod consensus;
pub use consensus::{Donor, Position, consensus};

#[cfg(any(target_os = "linux", target_os = "android", test))]
mod linux;
#[cfg(any(target_os = "macos", test))]
mod mac;
#[cfg(windows)]
mod windows;

#[cfg(any(target_os = "linux", target_os = "android"))]
use linux::gateway;
#[cfg(target_os = "macos")]
use mac::gateway;
#[cfg(windows)]
use windows::gateway;

/// Read the current physical IPv4 gateway without probing the network.
/// Replace the previous token on every sample, including absence. Restricted
/// mobile platforms (including iOS) and IPv6-only networks may have no evidence.
pub async fn token(scope: [u8; 32]) -> Option<[u8; 32]> {
    if scope == [0; 32] {
        return None;
    }
    let address = tokio::time::timeout(std::time::Duration::from_secs(5), gateway())
        .await
        .ok()??;
    digest(scope, &address)
}

#[cfg(not(any(
    target_os = "linux",
    target_os = "android",
    target_os = "macos",
    windows
)))]
fn gateway() -> std::future::Ready<Option<String>> {
    std::future::ready(None)
}

fn digest(scope: [u8; 32], address: &str) -> Option<[u8; 32]> {
    use ring::hmac;
    let mut parts = address.split([':', '-']);
    let mut bytes = [0; 6];
    for byte in &mut bytes {
        let part = parts.next()?;
        if part.len() > 2 || !part.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        *byte = u8::from_str_radix(part, 16).ok()?;
    }
    // Exclude multicast, locally administered, VRRP, HSRP and common VM prefixes.
    if parts.next().is_some()
        || bytes[0] & 3 != 0
        || bytes == [0; 6]
        || matches!(
            bytes,
            [0, 0, 0x5e, ..]
                | [0, 0, 0x0c, 7, 0xac, _]
                | [0, 0x50, 0x56, ..]
                | [0, 0x15, 0x5d, ..]
                | [8, 0, 0x27, ..]
                | [0, 0x0c, 0x29, ..]
                | [0, 5, 0x69, ..]
                | [0, 0x1c, 0x14, ..]
        )
    {
        return None;
    }
    let mut mac = hmac::Context::with_key(&hmac::Key::new(hmac::HMAC_SHA256, &scope));
    mac.update(b"anima/physical-gateway/v1\0");
    mac.update(&bytes);
    mac.sign().as_ref().try_into().ok()
}

#[cfg(any(target_os = "macos", windows))]
async fn command(path: &std::path::Path, args: &[&str]) -> Option<String> {
    use std::process::Stdio;
    let output = tokio::process::Command::new(path)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .output()
        .await
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8(output.stdout).ok())?
}

#[cfg(test)]
mod tests;
