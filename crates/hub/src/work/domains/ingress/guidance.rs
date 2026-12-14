use std::{fmt::Write as _, net::IpAddr, path::Path};

use sha2::{Digest, Sha256};

use crate::{
    config::Config,
    fleet::targets::{AddressPolicy, public_unicast},
};

pub(in crate::work::domains) struct Guidance {
    pub target: Option<IpAddr>,
    pub digest: String,
}

impl Guidance {
    pub fn derive(config: &Config, zone: &str, revision: Option<i32>) -> Self {
        let routes = &config.routes;
        let configured = routes.public_address;
        let enabled = cfg!(unix)
            && routes.socket.is_some()
            && routes.proxy_uid.is_some()
            && config.hosted_cloud_key_file.is_none();
        let target = configured.filter(|ip| enabled && eligible(*ip));

        let mut hash = Sha256::new();
        hash.update(b"anima-hosting-manual-ingress-v1\0ANIMA_ROUTES_PUBLIC_ADDRESS\0");
        hash.update(revision.unwrap_or_default().to_be_bytes());
        hash.update([u8::from(enabled)]);
        address(&mut hash, configured);
        address(&mut hash, target);
        text(&mut hash, zone.as_bytes());
        text(&mut hash, config.listen.to_string().as_bytes());
        listener(&mut hash, routes.socket.as_deref(), routes.proxy_uid);
        let mut digest = String::with_capacity(64);
        for byte in hash.finalize() {
            let _ = write!(digest, "{byte:02x}");
        }
        Self { target, digest }
    }
}

/// The route proof compares canonical answers with the configured address as written.
fn eligible(ip: IpAddr) -> bool {
    let six_to_four = matches!(ip, IpAddr::V6(address) if address.segments()[0] == 0x2002);
    !six_to_four
        && ip == ip.to_canonical()
        && public_unicast(ip)
        && AddressPolicy::default().permits(ip)
}

fn text(hash: &mut Sha256, bytes: &[u8]) {
    hash.update((bytes.len() as u64).to_be_bytes());
    hash.update(bytes);
}

fn address(hash: &mut Sha256, ip: Option<IpAddr>) {
    match ip {
        Some(IpAddr::V4(ip)) => {
            hash.update([4]);
            hash.update(ip.octets());
        }
        Some(IpAddr::V6(ip)) => {
            hash.update([6]);
            hash.update(ip.octets());
        }
        None => hash.update([0]),
    }
}

fn listener(hash: &mut Sha256, socket: Option<&Path>, uid: Option<u32>) {
    let socket = socket.map_or(&[][..], |path| path.as_os_str().as_encoded_bytes());
    hash.update([u8::from(!socket.is_empty()), u8::from(uid.is_some())]);
    text(hash, socket);
    hash.update(uid.unwrap_or_default().to_be_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn h116_guidance_accepts_public_v4_and_v6_and_refuses_mapped_configuration() {
        for known in ["8.8.8.8", "2606:4700:4700::1111"] {
            assert!(eligible(known.parse().unwrap()), "{known}");
        }
        for refused in [
            "::ffff:8.8.8.8",
            "::ffff:10.1.2.3",
            "10.1.2.3",
            "100.89.1.2",
            "127.0.0.1",
            "169.254.169.254",
            "192.0.2.4",
            "fc00::5",
            "2001:db8::1",
            "2002:a01:203::1",
        ] {
            assert!(!eligible(refused.parse().unwrap()), "{refused}");
        }
    }
}
