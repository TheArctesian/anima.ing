//! Only query a location leaf when the machine identifies the matching provider.
//! No token exchanges, instance documents, DNS, proxies or redirects.
use super::{Provider, bounded};
use std::fs::File;
use std::time::Duration;

const HETZNER: &str = "http://169.254.169.254/hetzner/v1/metadata/availability-zone";
const DIGITAL_OCEAN: &str = "http://169.254.169.254/metadata/v1/region";
const GOOGLE: &str = "http://169.254.169.254/computeMetadata/v1/instance/zone";

fn endpoint(vendor: &str) -> Option<(Provider, &'static str)> {
    match vendor.trim() {
        "Hetzner" => Some((Provider::Hetzner, HETZNER)),
        "DigitalOcean" => Some((Provider::DigitalOcean, DIGITAL_OCEAN)),
        "Google" => Some((Provider::Google, GOOGLE)),
        _ => None,
    }
}

pub(super) async fn discover() -> Option<(f64, f64)> {
    // A guest may see the host's DMI without sharing its metadata network.
    if [
        "/dev/incus",
        "/run/systemd/container",
        "/.dockerenv",
        "/run/.containerenv",
    ]
    .iter()
    .any(|path| std::path::Path::new(path).exists())
    {
        return None;
    }
    let vendor = bounded(File::open("/sys/class/dmi/id/sys_vendor").ok()?, 128)?;
    let (provider, url) = endpoint(&vendor)?;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(1))
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .ok()?;
    let mut request = client.get(url);
    if provider == Provider::Google {
        request = request.header("Metadata-Flavor", "Google");
    }
    let mut response = request.send().await.ok()?;
    if response.status() != reqwest::StatusCode::OK
        || (provider == Provider::Google && response.headers().get("metadata-flavor")? != "Google")
    {
        return None;
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if body.len() + chunk.len() > 128 {
            return None;
        }
        body.extend_from_slice(&chunk);
    }
    location(provider, std::str::from_utf8(&body).ok()?)
}

fn location(provider: Provider, text: &str) -> Option<(f64, f64)> {
    let name = if provider == Provider::Google {
        let (project, zone) = text
            .trim()
            .strip_prefix("projects/")?
            .split_once("/zones/")?;
        project.parse::<u64>().ok()?;
        zone
    } else {
        text
    };
    provider.region(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_recognised_machines_select_a_location_leaf() {
        for vendor in [
            "",
            "QEMU",
            "Amazon EC2",
            "Hetzner.example",
            "http://localhost/",
        ] {
            assert!(endpoint(vendor).is_none());
        }
        let (provider, url) = endpoint("Hetzner\n").unwrap();
        assert_eq!(
            url,
            "http://169.254.169.254/hetzner/v1/metadata/availability-zone"
        );
        assert_eq!(location(provider, "hil-dc1\n"), Some((45.52, -122.99)));
        assert_eq!(location(provider, "us-west"), None);
        assert_eq!(
            location(Provider::Google, "projects/123/zones/us-west1-b"),
            Some((45.6, -121.2))
        );
        assert_eq!(location(Provider::Google, "other/zones/us-west1-b"), None);
    }
}
