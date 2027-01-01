//! The network interfaces a batch announces (RA-075, TRL-004; K8 Section 4).

use std::time::Instant;

use daemon_core::readings::NetworkInterface;
use daemon_core::wire::BatchInterface;

use super::inventory::Watch;

#[derive(Debug, Default)]
pub struct NetworkWatch(Watch<Vec<NetworkInterface>>);

impl NetworkWatch {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The whole list to announce: the first read, a read that differs from the last one
    /// announced, and the same list again every 24 hours, so that a hub that was older than this
    /// member gets it after its update. A read that failed (`None`) announces nothing.
    pub fn changed(
        &mut self,
        read: Option<Vec<NetworkInterface>>,
        now: Instant,
    ) -> Option<Vec<BatchInterface>> {
        let announced = self.0.changed(read, now)?;
        Some(announced.iter().map(BatchInterface::from).collect())
    }
}

#[cfg(test)]
mod tests {
    use daemon_core::readings::InterfaceKind;

    use super::super::inventory::ANNOUNCE_EVERY;
    use super::*;

    fn wired(address: &str) -> NetworkInterface {
        NetworkInterface {
            kind: InterfaceKind::Wired,
            mac: Some([0x3c, 0x22, 0xfb, 0xaa, 0xbb, 0xcc]),
            ipv4: vec![address.parse().unwrap()],
            default_route: true,
        }
    }

    #[test]
    fn ra_075_interfaces_are_announced_first_when_they_change_and_each_day() {
        let mut watch = NetworkWatch::new();
        let start = Instant::now();
        assert_eq!(
            watch.changed(None, start),
            None,
            "nothing read, nothing said"
        );
        let first = watch
            .changed(Some(vec![wired("192.168.1.20/24")]), start)
            .unwrap();
        assert_eq!(first[0].ipv4, ["192.168.1.20/24"]);
        assert_eq!(
            watch.changed(Some(vec![wired("192.168.1.20/24")]), start),
            None
        );
        assert_eq!(
            watch.changed(None, start),
            None,
            "a failed read keeps the last list"
        );
        let moved = watch
            .changed(Some(vec![wired("10.0.0.5/16")]), start)
            .unwrap();
        assert_eq!(moved[0].ipv4, ["10.0.0.5/16"]);
        assert_eq!(watch.changed(Some(Vec::new()), start), Some(Vec::new()));
        assert_eq!(
            watch.changed(Some(Vec::new()), start + ANNOUNCE_EVERY),
            Some(Vec::new())
        );
    }
}
