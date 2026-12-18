//! No iproute2, netlink socket, DNS or egress needed in the `AnimaOS` sandbox.
use std::net::Ipv4Addr;

#[cfg(any(target_os = "linux", target_os = "android"))]
pub(super) async fn gateway() -> Option<String> {
    tokio::task::spawn_blocking(|| {
        let table = std::fs::read_to_string("/proc/net/route").ok()?;
        let (interface, router) = default_route(&table)?;
        if !hardware(interface)? {
            return None;
        }
        let arp = std::fs::read_to_string("/proc/net/arp").ok()?;
        let address = neighbour(&arp, interface, router)?;
        let current = std::fs::read_to_string("/proc/net/route").ok()?;
        (default_route(&current)? == (interface, router)).then(|| address.to_owned())
    })
    .await
    .ok()?
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn hardware(interface: &str) -> Option<bool> {
    let path = std::path::Path::new("/sys/class/net").join(interface);
    let read = |name: &str| std::fs::read_to_string(path.join(name)).ok();
    let device = path.join("device").canonicalize().ok()?;
    let driver = device.join("driver").canonicalize().ok()?;
    Some(
        read("type")?.trim() == "1"
            && read("carrier")?.trim() == "1"
            && read("ifindex")? == read("iflink")?
            && physical_driver(device.to_str()?, driver.file_name()?.to_str()?),
    )
}

fn physical_driver(device: &str, driver: &str) -> bool {
    device.starts_with("/sys/devices/")
        && !device.contains("/virtual/")
        && !device.contains("/virtio")
        && !device.contains("/vmbus")
        && !matches!(
            driver,
            "virtio_net"
                | "hv_netvsc"
                | "vmxnet3"
                | "xen-netfront"
                | "ena"
                | "gve"
                | "netvsc"
                | "veth"
        )
}

fn default_route(table: &str) -> Option<(&str, Ipv4Addr)> {
    let mut selected = None;
    for line in table.lines().skip(1) {
        let fields: Vec<_> = line.split_whitespace().collect();
        let mask = u32::from_str_radix(fields.get(7)?, 16).ok()?;
        if mask == 0x80 || mask == 0x8000_0000 {
            return None; // split default
        }
        if mask != 0 {
            continue;
        }
        let name = fields[0];
        if selected.is_some()
            || fields[1] != "00000000"
            || fields[3] != "0003"
            || !name.bytes().all(|b| b.is_ascii_alphanumeric())
            || !["en", "eth", "wl"]
                .iter()
                .any(|prefix| name.starts_with(prefix))
        {
            return None;
        }
        let router = Ipv4Addr::from(u32::from_str_radix(fields[2], 16).ok()?.to_ne_bytes());
        if !router.is_private() {
            return None;
        }
        selected = Some((name, router));
    }
    selected
}

fn neighbour<'a>(arp: &'a str, interface: &str, router: Ipv4Addr) -> Option<&'a str> {
    let mut selected = None;
    for line in arp.lines().skip(1) {
        let fields: Vec<_> = line.split_whitespace().collect();
        if fields.first()?.parse::<Ipv4Addr>().ok()? != router || *fields.get(5)? != interface {
            continue;
        }
        if selected.is_some() || fields[1] != "0x1" || fields[2] != "0x2" {
            return None;
        }
        selected = Some(fields[3]);
    }
    selected
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confined_daemon_requires_one_dynamic_neighbour_on_the_physical_default() {
        let route = "Iface Destination Gateway Flags RefCnt Use Metric Mask\nenp1s0 00000000 0101A8C0 0003 0 0 100 00000000";
        let (name, router) = default_route(route).unwrap();
        let arp = "IP address HW type Flags HW address Mask Device\n192.168.1.1 0x1 0x2 10:20:30:40:50:60 * enp1s0";
        assert_eq!(neighbour(arp, name, router), Some("10:20:30:40:50:60"));
        assert!(neighbour(arp, "eth0", router).is_none());
        assert!(neighbour(&arp.replace("0x2", "0x0"), name, router).is_none());
        let second = "eth1 00000000 0100000A 0003 0 0 200 00000000";
        assert!(default_route(&format!("{route}\n{second}")).is_none());
        assert!(
            default_route(&format!(
                "{route}\ntun0 00000000 00000000 0001 0 0 1 00000080"
            ))
            .is_none()
        );
        for overlay in ["tun0", "tailscale0", "wg0", "br0", "docker0", "../net"] {
            assert!(default_route(&route.replace(name, overlay)).is_none());
        }
        assert!(physical_driver(
            "/sys/devices/pci0000:00/0000:00:10.0",
            "igc"
        ));
        assert!(!physical_driver(
            "/sys/devices/pci0000:00/virtio0",
            "virtio_net"
        ));
        assert!(!physical_driver("/sys/devices/virtual/net/eth0", "veth"));
    }
}
