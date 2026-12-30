//! The few words of nftables that our rules use. An unknown one ends the test.
use std::net::IpAddr;

use crate::network::Net;

pub struct Packet<'a> {
    pub card: &'a str,
    pub from: IpAddr,
    pub to: IpAddr,
    pub port: u16,
}

/// Whether the packet passes the rules that were loaded `age` seconds ago.
pub fn passes(rules: &str, age: u32, packet: &Packet) -> bool {
    let mut lines = rules.lines().map(str::trim);
    let home = lines.clone().find_map(|line| {
        let words: Vec<_> = line.split(' ').collect();
        let ["elements", "=", "{", card, "timeout", seconds, "}"] = words[..] else {
            return None;
        };
        let seconds: u32 = seconds.strip_suffix('s').unwrap().parse().unwrap();
        (age < seconds).then(|| card.trim_matches('"'))
    });
    let decided = lines.find(|line| {
        let rule = line.ends_with(" accept") || line.ends_with(" drop");
        let words = line.split(' ').filter(|word| !["{", "}"].contains(word));
        rule && fits(&words.collect::<Vec<_>>(), home, packet)
    });
    decided.is_none_or(|line| line.ends_with(" accept"))
}

fn fits(words: &[&str], home: Option<&str>, packet: &Packet) -> bool {
    match words {
        ["iifname", "@home", rest @ ..] => home == Some(packet.card) && fits(rest, home, packet),
        ["ip", "saddr", net, rest @ ..] => {
            let (base, prefix) = net.split_once('/').unwrap();
            let net = Net::new(base.parse().unwrap(), prefix.parse().unwrap());
            matches!(packet.from, IpAddr::V4(from) if net.holds(from)) && fits(rest, home, packet)
        }
        ["ip", "daddr", own, rest @ ..] => {
            own.parse::<IpAddr>().unwrap() == packet.to && fits(rest, home, packet)
        }
        ["tcp", "dport", ports @ .., "accept" | "drop"] => {
            let mut ports = ports.iter().map(|word| word.trim_end_matches(','));
            ports.any(|word| word.parse::<u16>().unwrap() == packet.port)
        }
        ["udp", ..] => false,
        _ => panic!("an unknown rule: {words:?}"),
    }
}
