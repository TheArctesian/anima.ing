use super::*;
use std::os::unix::fs::PermissionsExt as _;

#[test]
fn provider_scoped_regions_and_zones() {
    use Provider::{Aws, Azure, DigitalOcean, Google, Hetzner, Vultr};
    for (provider, name, point) in [
        (Hetzner, "hil", (45.52, -122.99)),
        (Hetzner, "hil-dc1", (45.52, -122.99)),
        (Hetzner, "ASH-DC1", (39.04, -77.49)),
        (Hetzner, "fsn1-dc14", (50.48, 11.94)),
        (Hetzner, "hel1-dc2", (60.17, 24.94)),
        (Hetzner, "nbg1-dc3", (49.45, 11.08)),
        (Hetzner, "sin-dc1", (1.35, 103.82)),
        (Aws, "eu-west-1", (53.35, -6.26)),
        (Aws, "us-west-2a", (45.84, -119.7)),
        (Google, "us-west1-b", (45.6, -121.2)),
        (Azure, "westus2-1", (47.23, -119.85)),
        (DigitalOcean, "nyc2", (40.7, -74.)),
        (Vultr, "ewr", (40.74, -74.17)),
    ] {
        assert_eq!(provider.region(name), Some(point), "{name}");
    }
    for (provider, name) in [
        (Hetzner, "hil-dc1.example"),
        (Hetzner, "hil-dc2"),
        (Aws, "hil"),
        (Aws, "us-west-2-lax-1a"),
        (Google, "us-west1-abc"),
        (Azure, "westus2-12"),
        (DigitalOcean, "sfo3a"),
        (Vultr, "unknown"),
    ] {
        assert_eq!(provider.region(name), None, "{name}");
    }
}

#[test]
fn cloud_init_requires_provider_and_unambiguous_physical_evidence() {
    assert_eq!(
        cloud_init(
            r#"{"v1":{"cloud_name":"hetzner","region":"us-west","availability_zone":"hil-dc1"}}"#
        ),
        Some((45.52, -122.99))
    );
    assert_eq!(
        cloud_init(r#"{"v1":{"platform":"ec2","region":"eu-west-1"}}"#),
        Some((53.35, -6.26))
    );
    for record in [
        r#"{"v1":{"region":"us-east-1"}}"#,
        r#"{"v1":{"cloud_name":"nocloud","region":"hil"}}"#,
        r#"{"v1":{"cloud_name":"aws","region":"us-east-1","availability_zone":"us-west-2b"}}"#,
        r#"{"v1":{"cloud_name":"azure","region":"fra1"}}"#,
        r#"{"v1":{"cloud_name":"hetzner","region":"eu-central"}}"#,
        r#"{"v1":{"cloud_name":"hetzner"},"user_data":{"region":"hil"}}"#,
        "malformed",
    ] {
        assert_eq!(cloud_init(record), None);
    }
}

#[test]
fn oversized_or_untrusted_records_are_ignored() {
    assert_eq!(bounded(&b"hil"[..], 3).as_deref(), Some("hil"));
    assert!(bounded(&b"hilx"[..], 3).is_none());
    assert!(bounded(&b"\xff"[..], 3).is_none());
    let directory = std::env::temp_dir().join(format!("atlas-region-{}", std::process::id()));
    std::fs::create_dir(&directory).unwrap();
    let path = directory.join("region");
    std::fs::write(&path, "hetzner:hil-dc1").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o666)).unwrap();
    assert!(!protected(&path.metadata().unwrap()));
    assert!(trusted(path.to_str().unwrap(), 128).is_none());
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(directory).unwrap();
}

#[test]
fn hosted_placement_requires_provider_and_one_known_region() {
    assert_eq!(hosted("hetzner:hil-dc1\n"), Some((45.52, -122.99)));
    for invalid in [
        "hil",
        "unknown:hil",
        "aws:hil",
        "hetzner:hil\naws:us-east-1",
    ] {
        assert_eq!(hosted(invalid), None);
    }
}
