//! A live remote session holds an unattended restart (ROL-059). Sessions reach the device's
//! loopback services (SSH, RDP, VNC) through the Anima link, so each one is an established TCP
//! connection whose local port is a session port. The kernel's tables are read, never trusted:
//! a line that does not parse is skipped.
use std::{fs::File, io::Read as _};

const TABLES: [&str; 2] = ["/proc/net/tcp", "/proc/net/tcp6"];
const TABLE_LIMIT: u64 = 8 << 20;
const ESTABLISHED: &str = "01";

/// The session ports with at least one established connection in `table`, in table order.
#[must_use]
pub fn live(table: &str, ports: &[u16]) -> Vec<u16> {
    let mut found = Vec::new();
    for line in table.lines().skip(1) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let (Some(local), Some(state)) = (fields.get(1), fields.get(3)) else {
            continue;
        };
        if *state != ESTABLISHED {
            continue;
        }
        let Some(port) = local_port(local) else {
            continue;
        };
        if ports.contains(&port) && !found.contains(&port) {
            found.push(port);
        }
    }
    found
}

/// `ADDRESS:PORT` in hexadecimal; the address is 8 or 32 digits.
fn local_port(local: &str) -> Option<u16> {
    let (address, port) = local.split_once(':')?;
    let hex = |text: &str| text.bytes().all(|b| b.is_ascii_hexdigit());
    if !matches!(address.len(), 8 | 32) || !hex(address) || port.len() != 4 || !hex(port) {
        return None;
    }
    u16::from_str_radix(port, 16).ok()
}

/// The session ports in use now. A table that cannot be read is an error: the restart waits.
///
/// # Errors
/// A connection table could not be read.
pub fn observe(ports: &[u16]) -> std::io::Result<Vec<u16>> {
    let mut found = Vec::new();
    for table in TABLES {
        let mut text = String::new();
        match File::open(table) {
            Ok(file) => {
                file.take(TABLE_LIMIT).read_to_string(&mut text)?;
            }
            // A kernel without IPv6 has no second table.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound && table.ends_with('6') => {
                continue;
            }
            Err(error) => return Err(error),
        }
        for port in live(&text, ports) {
            if !found.contains(&port) {
                found.push(port);
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::{live, local_port};
    use proptest::prelude::*;

    const HEADER: &str = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n";

    #[test]
    fn an_established_connection_to_a_session_port_is_a_live_session() {
        let table = format!(
            "{HEADER}   0: 0100007F:0016 0100007F:A1B2 01 00000000:00000000 00:00000000 00000000     0        0 1 1 0\n   1: 0100007F:0D3D 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 2 1 0\n"
        );
        assert_eq!(live(&table, &[22, 3389, 5900]), [22]);
    }

    #[test]
    fn a_listener_or_the_client_side_of_a_connection_is_not_a_session() {
        let table = format!(
            "{HEADER}   0: 0100007F:0D3D 00000000:0000 0A 0:0 0:0 0 0 0 1\n   1: 0100007F:A1B2 0100007F:0016 01 0:0 0:0 0 0 0 1\n"
        );
        assert_eq!(live(&table, &[22, 3389]), Vec::<u16>::new());
    }

    #[test]
    fn the_ipv6_table_counts_too() {
        let table = format!(
            "{HEADER}   0: 00000000000000000000000001000000:170C 00000000000000000000000001000000:C350 01 0:0 0:0 0 0 0 1\n"
        );
        assert_eq!(live(&table, &[5900]), [5900]);
    }

    #[test]
    fn malformed_addresses_are_skipped() {
        for local in [
            "0100007F",
            "0100007F:16",
            "XYZ0007F:0016",
            "0100007F:00016",
            ":0016",
            "",
        ] {
            assert_eq!(local_port(local), None, "{local}");
        }
    }

    proptest! {
        #[test]
        fn any_table_text_gives_only_listed_ports(text in "\\PC{0,800}", ports in proptest::collection::vec(any::<u16>(), 0..4)) {
            for port in live(&text, &ports) {
                prop_assert!(ports.contains(&port));
            }
        }
    }
}
