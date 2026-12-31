//! The network interfaces a batch announces (RA-075, TRL-004; K8 Section 4).

use daemon_core::readings::NetworkInterface;
use daemon_core::wire::BatchInterface;

#[derive(Debug, Default)]
pub struct NetworkWatch {
    announced: Option<Vec<NetworkInterface>>,
}

impl NetworkWatch {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The whole list to announce: the first read, then a read that differs from the last one
    /// announced. A read that failed (`None`) announces nothing.
    pub fn changed(&mut self, read: Option<Vec<NetworkInterface>>) -> Option<Vec<BatchInterface>> {
        let read = read?;
        if self.announced.as_ref() == Some(&read) {
            return None;
        }
        let announce = read.iter().map(BatchInterface::from).collect();
        self.announced = Some(read);
        Some(announce)
    }
}

#[cfg(test)]
mod tests {
    use daemon_core::readings::InterfaceKind;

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
    fn ra_075_interfaces_are_announced_first_then_only_when_they_change() {
        let mut watch = NetworkWatch::new();
        assert_eq!(watch.changed(None), None, "nothing read, nothing said");
        let first = watch.changed(Some(vec![wired("192.168.1.20/24")])).unwrap();
        assert_eq!(first[0].ipv4, ["192.168.1.20/24"]);
        assert_eq!(watch.changed(Some(vec![wired("192.168.1.20/24")])), None);
        assert_eq!(
            watch.changed(None),
            None,
            "a failed read keeps the last list"
        );
        let moved = watch.changed(Some(vec![wired("10.0.0.5/16")])).unwrap();
        assert_eq!(moved[0].ipv4, ["10.0.0.5/16"]);
        assert_eq!(watch.changed(Some(Vec::new())), Some(Vec::new()));
    }
}
