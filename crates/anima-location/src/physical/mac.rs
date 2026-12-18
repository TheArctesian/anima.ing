use std::net::Ipv4Addr;

#[cfg(target_os = "macos")]
pub(super) async fn gateway() -> Option<String> {
    use super::command;
    let read_table = || command("/usr/sbin/netstat".as_ref(), &["-rn", "-f", "inet"]);
    let table = read_table().await?;
    let (interface, router) = default_route(&table)?;
    let ports = command(
        "/usr/sbin/networksetup".as_ref(),
        &["-listallhardwareports"],
    )
    .await?;
    if !physical_port(&ports, interface) {
        return None;
    }
    let arp = command("/usr/sbin/arp".as_ref(), &["-n", &router.to_string()]).await?;
    let address = neighbour(&arp, interface, router)?;
    (default_route(&read_table().await?)? == (interface, router)).then(|| address.to_owned())
}

fn default_route(table: &str) -> Option<(&str, Ipv4Addr)> {
    let mut selected = None;
    for line in table.lines() {
        let mut fields = line.split_whitespace();
        match fields.next() {
            Some("default") => (),
            Some(dest) if dest.ends_with("/1") => return None,
            _ => continue,
        }
        let router = fields.next()?.parse::<Ipv4Addr>().ok()?;
        let flags = fields.next()?;
        let interface = fields.next()?;
        if selected.is_some()
            || !router.is_private()
            || !flags.contains("UG")
            || interface.strip_prefix("en")?.parse::<u32>().is_err()
        {
            return None;
        }
        selected = Some((interface, router));
    }
    selected
}

fn physical_port(ports: &str, interface: &str) -> bool {
    let mut lines = ports.lines();
    while let Some(line) = lines.next() {
        if let Some(kind) = line.strip_prefix("Hardware Port: ")
            && lines
                .next()
                .and_then(|device| device.strip_prefix("Device: "))
                == Some(interface)
        {
            return kind == "Wi-Fi" || kind.contains("Ethernet") && !kind.contains("Virtual");
        }
    }
    false
}

fn neighbour<'a>(arp: &'a str, interface: &str, router: Ipv4Addr) -> Option<&'a str> {
    let parts: Vec<_> = arp.split_whitespace().collect();
    let ["?", address, "at", mac, "on", name, tail @ ..] = parts.as_slice() else {
        return None;
    };
    (*address == format!("({router})")
        && *name == interface
        && !tail.contains(&"permanent")
        && !tail.contains(&"at"))
    .then_some(*mac)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mac_requires_one_hardware_route_and_matching_arp() {
        let table = "Destination Gateway Flags Netif Expire\ndefault 10.2.3.1 UGScg en0";
        let (interface, router) = default_route(table).unwrap();
        let ports =
            "Hardware Port: Wi-Fi\nDevice: en0\n\nHardware Port: Thunderbolt Bridge\nDevice: en1";
        assert!(physical_port(ports, interface));
        assert!(!physical_port(ports, "en1"));
        let arp = "? (10.2.3.1) at 10:20:30:4:5:6 on en0 ifscope [ethernet]";
        assert_eq!(neighbour(arp, interface, router), Some("10:20:30:4:5:6"));
        assert!(neighbour(arp, "en2", router).is_none());
        assert!(default_route(&table.replace("en0", "utun2")).is_none());
        assert!(default_route(&format!("{table}\ndefault 10.0.0.1 UGSc en1")).is_none());
        assert!(default_route(&format!("{table}\n0/1 10.0.0.1 UGSc utun2")).is_none());
    }
}
