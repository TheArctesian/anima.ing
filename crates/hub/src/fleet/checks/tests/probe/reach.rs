//! CHK-001.

use std::net::IpAddr;

use super::support::{Reply, env, serve, strict_env, target};
use crate::fleet::checks::{
    config::{CheckConfig, HttpConfig},
    probe::{ProbeResult, probe},
};

fn ip(text: &str) -> IpAddr {
    text.parse().unwrap()
}

fn assert_refused(result: &ProbeResult) {
    assert!(!result.ok);
    assert_eq!(
        result.message.as_deref(),
        Some("the address is not permitted")
    );
    assert_eq!(result.resolved_ip, None);
}

fn http(url: &str) -> CheckConfig {
    CheckConfig::Http(HttpConfig::new(url))
}

#[tokio::test]
async fn default_policy_refuses_http_to_literal_addresses_without_connecting() {
    let server = serve(None, |_| Reply::ok("hi")).await;
    let port = server.addr.port();
    let urls = [
        format!("http://127.0.0.1:{port}/"),
        format!("http://[::1]:{port}/"),
        format!("http://[::ffff:127.0.0.1]:{port}/"),
        format!("http://2130706433:{port}/"),
        format!("http://0x7f.1:{port}/"),
        "http://169.254.169.254/latest/meta-data/".to_owned(),
    ];
    for url in urls {
        let result = probe(&target("unused"), &http(&url), None, &strict_env()).await;
        assert_refused(&result);
    }
    assert_eq!(
        server.connections.load(std::sync::atomic::Ordering::SeqCst),
        0
    );
}

#[tokio::test]
async fn default_policy_refuses_a_host_name_that_resolves_to_a_refused_address() {
    let server = serve(None, |_| Reply::ok("hi")).await;
    let mut env = strict_env();
    let hosts = [
        ("loop.test", "127.0.0.1"),
        ("meta.test", "169.254.169.254"),
        ("mapped.test", "::ffff:127.0.0.1"),
    ];
    env.overrides.hosts = hosts
        .iter()
        .map(|(n, a)| ((*n).to_owned(), vec![ip(a)]))
        .collect::<std::collections::HashMap<_, _>>()
        .into();
    for (name, _) in hosts {
        let url = format!("http://{name}:{}/", server.addr.port());
        assert_refused(&probe(&target("unused"), &http(&url), None, &env).await);
    }
    assert_eq!(
        server.connections.load(std::sync::atomic::Ordering::SeqCst),
        0
    );
}

#[tokio::test]
async fn a_host_with_one_refused_and_one_allowed_address_connects_only_to_the_allowed_one() {
    let server = serve(None, |_| Reply::ok("hi")).await;
    let mut env = env();
    env.overrides.hosts = [(
        "both.test".to_owned(),
        vec![ip("169.254.169.254"), ip("127.0.0.1")],
    )]
    .into_iter()
    .collect::<std::collections::HashMap<_, _>>()
    .into();
    let url = format!("http://both.test:{}/", server.addr.port());
    let result = probe(&target("x"), &http(&url), None, &env).await;
    assert!(result.ok, "{:?}", result.message);
    assert_eq!(result.resolved_ip, Some(ip("127.0.0.1")));
}

#[tokio::test]
async fn tcp_and_tls_and_icmp_refuse_refused_hosts_by_literal_and_by_name() {
    let mut env = strict_env();
    env.overrides.hosts = [("loop.test".to_owned(), vec![ip("127.0.0.1")])]
        .into_iter()
        .collect::<std::collections::HashMap<_, _>>()
        .into();
    let configs = [
        CheckConfig::Tcp {
            port: 9,
            timeout_ms: 1000,
        },
        CheckConfig::Tls {
            port: 9,
            server_name: None,
            timeout_ms: 1000,
        },
        CheckConfig::Icmp {
            timeout_ms: 1000,
            ip_version: crate::fleet::checks::config::IpVersion::V4,
        },
    ];
    for config in &configs {
        for host in [
            "127.0.0.1",
            "169.254.169.254",
            "loop.test",
            "::ffff:127.0.0.1",
        ] {
            let result = probe(&target(host), config, None, &env).await;
            if host == "::ffff:127.0.0.1" && matches!(config, CheckConfig::Icmp { .. }) {
                assert!(!result.ok); // no IPv4 address of that name: refused either way
                continue;
            }
            assert_refused(&result);
        }
    }
}

/// Q2-09, P3-003.
#[tokio::test]
async fn an_ip_literal_in_loose_brackets_is_judged_by_the_policy() {
    let tcp = CheckConfig::Tcp {
        port: 9,
        timeout_ms: 1000,
    };
    for host in ["[127.0.0.1]", "[[::1]]", "[::1", "::1]"] {
        assert_refused(&probe(&target(host), &tcp, None, &strict_env()).await);
    }
}
