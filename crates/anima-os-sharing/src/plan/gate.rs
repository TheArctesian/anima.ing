//! The rules of our own table in front of Samba and of the two programs that announce it.
//!
//! The table stands beside the firewall of `NixOS`, and a packet must pass both. It drops the ports
//! for each network card, also for the loopback, through which the private link of Anima arrives.
//! Only an open gate has a rule before that, for one card and the private networks at it.
use crate::network::Place;

pub const TABLE: &str = "anima_shares";

/// Samba, and the web answer of `wsdd` with the name of the server.
const TCP: &str = "tcp dport { 445, 5357 }";
/// Windows and Apple computers look for servers here.
const UDP: &str = "udp dport { 3702, 5353 }";
/// `NetBIOS` has no program here, and it never gets one by accident.
const OLD: [&str; 2] = ["tcp dport 139", "udp dport { 137, 138 }"];

/// The gate for one place, or for none.
pub fn rules(open: Option<&Place>) -> String {
    let mut lines = vec!["type filter hook input priority -5; policy accept;".to_owned()];
    if let Some(place) = open {
        // A computer at the same card, whatever the networks of the house are.
        let mut sources = vec!["ip6 saddr fe80::/10".to_owned()];
        sources.extend(place.networks.iter().map(|net| {
            let family = if net.base.is_ipv4() { "ip" } else { "ip6" };
            format!("{family} saddr {}/{}", net.base, net.prefix)
        }));
        for source in sources {
            for ports in [TCP, UDP] {
                let card = &place.interface;
                lines.push(format!("iifname \"{card}\" {source} {ports} accept"));
            }
        }
    }
    lines.extend(
        [TCP, UDP]
            .iter()
            .chain(&OLD)
            .map(|ports| format!("{ports} drop")),
    );
    let lines = lines.join("\n    ");
    format!(
        "destroy table inet {TABLE}\ntable inet {TABLE} {{\n  chain input {{\n    {lines}\n  }}\n}}\n"
    )
}
