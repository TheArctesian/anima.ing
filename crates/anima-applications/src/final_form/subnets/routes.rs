//! The routes of Linux and the networks of the engine, as the program reads them before the plan
//! of a start (K10 Section 6.4.4).
use super::Block;

/// The types of route that name no network to route to: the next table (`THROW`), and the
/// addresses of an interface and of its broadcast, which the program reads from the interfaces.
#[cfg(any(target_os = "linux", test))]
const LEFT_OUT: [&str; 5] = ["THROW", "LOCAL", "BROADCAST", "MULTICAST", "ANYCAST"];

/// The destination of each route of each table of `/proc/net/fib_trie`: the table `Main` and each
/// other table, such as the table 52 where Tailscale puts the routes that it accepts. The default
/// route and each route of a type of [`LEFT_OUT`] are left out, thus also the entries of the table
/// `Local`. A line `+--` is a node of the trie, not a route.
#[cfg(any(target_os = "linux", test))]
pub(crate) fn routes(trie: &str) -> Vec<Block> {
    let mut leaf: Option<std::net::Ipv4Addr> = None;
    let mut blocks = Vec::new();
    for line in trie.lines() {
        let line = line.trim_start();
        if let Some(address) = line.strip_prefix("|-- ") {
            leaf = address.trim().parse().ok();
        } else if let Some(route) = line.strip_prefix('/') {
            let mut words = route.split_whitespace();
            let prefix = words.next().and_then(|prefix| prefix.parse::<u8>().ok());
            let left_out = words.any(|word| LEFT_OUT.contains(&word));
            if let (Some(address), Some(prefix), false) =
                (leaf, prefix.filter(|prefix| *prefix > 0), left_out)
            {
                blocks.extend(Block::of(address, prefix));
            }
        } else {
            leaf = None;
        }
    }
    blocks.sort_unstable();
    blocks.dedup();
    blocks
}

/// The networks of the engine from the lines of `docker network inspect`: the name of a network,
/// then each of its subnets. An IPv6 subnet is left out; a network with no IPv4 subnet is kept.
pub(crate) fn engine_networks(lines: &str) -> Vec<(String, Vec<Block>)> {
    lines
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let name = words.next()?.to_owned();
            Some((name, words.filter_map(Block::parse).collect()))
        })
        .collect()
}
