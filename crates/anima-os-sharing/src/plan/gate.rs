//! The rules of our own table in front of Samba and of the two programs that announce it.
//!
//! The table stands beside the firewall of `NixOS`, and a packet must pass both. It drops the ports
//! for each network card, also for the loopback, through which the private link of Anima arrives.
//! Only an open gate has a rule before that, for one card and the private network at it.
//!
//! The network can change before `anima-os-sharing` sees it. So the rule for Samba also names the
//! address that this server has at home, and the card is in the table only for a while: without a
//! new look at the router the kernel closes the gate.
use crate::network::Place;

pub const TABLE: &str = "anima_shares";

/// Samba, and the web answer of `wsdd` with the name of the server.
const TCP: &str = "tcp dport { 445, 5357 }";
/// Windows and Apple computers look for servers here.
const UDP: &str = "udp dport { 3702, 5353 }";
/// `NetBIOS` has no program here, and it never gets one by accident.
const OLD: [&str; 2] = ["tcp dport 139", "udp dport { 137, 138 }"];

/// Seconds. A look comes each 15 seconds, or later when Samba stops or starts between two.
const OPEN: u32 = 60;

/// The same rules in place of a table that stands. When it is gone, `delete` fails, and nothing of
/// the rest is loaded. So new rules never hide that Samba ran without a table.
pub fn renewal(rules: &str) -> String {
    rules.replacen("destroy", "delete", 1)
}

/// The gate for one place, or for none.
pub fn rules(open: Option<&Place>) -> String {
    let mut cards = String::new();
    let mut lines = vec!["type filter hook input priority -5; policy accept;".to_owned()];
    if let Some(place) = open {
        let (card, own) = (&place.interface, place.address);
        let home = format!("ip saddr {}/{}", place.network.base, place.network.prefix);
        cards = format!("    elements = {{ \"{card}\" timeout {OPEN}s }}\n");
        // The questions of Windows and Apple computers go to an address for all.
        lines.push(format!("iifname @home {home} ip daddr {own} {TCP} accept"));
        lines.push(format!("iifname @home {home} {UDP} accept"));
    }
    let shut = [TCP, UDP].into_iter().chain(OLD);
    lines.extend(shut.map(|ports| format!("{ports} drop")));
    let lines = lines.join("\n    ");
    format!(
        "destroy table inet {TABLE}\ntable inet {TABLE} {{\n  set home {{\n    type ifname\n    \
         flags timeout\n{cards}  }}\n  chain input {{\n    {lines}\n  }}\n}}\n"
    )
}
