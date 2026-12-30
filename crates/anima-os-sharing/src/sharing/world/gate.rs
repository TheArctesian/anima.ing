//! The few words of nftables that our rules use. An unknown one ends the test.
use std::net::IpAddr;

use crate::network::Net;

pub fn passes(rules: &str, card: &str, from: IpAddr, port: u16) -> bool {
    let lines = rules.lines().map(str::trim);
    let lines = lines.filter(|line| line.ends_with(" accept") || line.ends_with(" drop"));
    for line in lines {
        let words: Vec<_> = line
            .split(' ')
            .filter(|word| !["{", "}"].contains(word))
            .collect();
        if fits(&words, card, from, port) {
            return line.ends_with(" accept");
        }
    }
    true
}

fn fits(words: &[&str], card: &str, from: IpAddr, port: u16) -> bool {
    match words {
        ["iifname", name, rest @ ..] => {
            *name == format!("\"{card}\"") && fits(rest, card, from, port)
        }
        ["ip" | "ip6", "saddr", net, rest @ ..] => {
            let (base, prefix) = net.split_once('/').unwrap();
            let net = Net::new(base.parse().unwrap(), prefix.parse().unwrap());
            net.holds(from) && fits(rest, card, from, port)
        }
        ["tcp", "dport", ports @ .., "accept" | "drop"] => {
            let mut ports = ports.iter().map(|word| word.trim_end_matches(','));
            ports.any(|word| word.parse::<u16>().unwrap() == port)
        }
        ["udp", ..] => false,
        _ => panic!("an unknown rule: {words:?}"),
    }
}
