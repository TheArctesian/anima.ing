//! The egress of the certificates reaches only public addresses (SF-460): the
//! authority and Cloudflare are on the public internet, so a private, shared, VPN, loopback or
//! reserved address is refused before a connection, also when the policy of the hub permits it.

use std::net::IpAddr;

use reqwest::{Method, Url, header::HeaderMap};

use crate::{
    fleet::targets::AddressPolicy,
    work::routes::certificates::egress::{Egress, EgressError, Request, public},
};

#[test]
fn host_038_only_public_unicast_addresses_are_public() {
    for refused in [
        "10.0.0.1",
        "172.16.0.1",
        "192.168.1.1",
        "100.64.0.1",
        "100.127.255.254",
        "127.0.0.1",
        "169.254.169.254",
        "0.1.2.3",
        "192.0.0.8",
        "192.0.2.1",
        "198.18.0.1",
        "224.0.0.1",
        "240.0.0.1",
        "2002:a00:1::1",
        "255.255.255.255",
        "::1",
        "::",
        "fd00::1",
        "fc00::1",
        "fe80::1",
        "ff02::1",
        "2001:db8::1",
        "::ffff:10.0.0.1",
    ] {
        let ip: IpAddr = refused.parse().unwrap();
        assert!(!public(ip), "{refused}");
    }
    for permitted in [
        "104.16.132.229",
        "172.65.32.248",
        "2606:4700::6810:84e5",
        "::ffff:8.8.8.8",
    ] {
        let ip: IpAddr = permitted.parse().unwrap();
        assert!(public(ip), "{permitted}");
    }
}

#[tokio::test]
async fn host_038_a_private_address_that_the_hub_policy_permits_is_refused_before_a_connection() {
    let policy = AddressPolicy::new(Vec::new());
    for private in ["https://10.0.0.1/directory", "https://[fd00::1]/directory"] {
        assert!(
            policy.permits(
                Url::parse(private)
                    .unwrap()
                    .host_str()
                    .unwrap()
                    .trim_matches(['[', ']'])
                    .parse()
                    .unwrap()
            )
        );
        let request = Request {
            method: Method::GET,
            url: Url::parse(private).unwrap(),
            headers: HeaderMap::new(),
            body: None,
        };
        let refused = Egress::new(policy.clone()).send(request).await;
        assert!(matches!(refused, Err(EgressError::Target)), "{private}");
    }
}
