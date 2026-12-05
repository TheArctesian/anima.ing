use std::net::{Ipv4Addr, Ipv6Addr};
use std::path::PathBuf;

use tokio::net::{TcpListener, TcpStream};

use super::{CGROUP_ROOT, Endpoint, RuntimeTree, Socket, in_table, owns, socket, start, text};

const HEADER: &str =
    "sl local_address rem_address st tx_queue tr tm->when retrnsmt uid timeout inode";

fn row(
    (local, local_port): ([u8; 4], u16),
    (remote, remote_port): ([u8; 4], u16),
    uid: u32,
    inode: u64,
) -> String {
    let (local, remote) = (u32::from_ne_bytes(local), u32::from_ne_bytes(remote));
    format!(
        "0: {local:08X}:{local_port:04X} {remote:08X}:{remote_port:04X} 01 0:0 0:0 0 {uid} 0 {inode}"
    )
}

#[test]
fn addresses_and_both_ports_must_match_a_unique_established_socket() {
    let endpoint = Endpoint {
        local: "127.0.0.1:41337".parse().unwrap(),
        remote: "127.0.0.1:53342".parse().unwrap(),
    };
    let loopback = Ipv4Addr::LOCALHOST.octets();
    let reverse = row((loopback, 53342), (loopback, 41337), 17, 84);
    let other_address = row((loopback, 41337), ([127, 0, 0, 2], 53342), 77, 85);
    let right = row((loopback, 41337), (loopback, 53342), 42, 778);
    let table = format!("{HEADER}\n{reverse}\n{other_address}\n{right}");
    assert_eq!(
        in_table(&table, false, endpoint).unwrap(),
        Some(Socket {
            uid: 42,
            inode: 778
        })
    );
    assert!(in_table(&format!("{table}\n{right}"), false, endpoint).is_err());
    assert_eq!(
        in_table(
            &format!("{HEADER}\n{reverse}\n{other_address}"),
            false,
            endpoint
        )
        .unwrap(),
        None
    );
}

#[tokio::test]
async fn the_peer_inode_is_held_by_the_exact_connected_process() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let outbound = TcpStream::connect(listener.local_addr().unwrap())
        .await
        .unwrap();
    let (_server, _) = listener.accept().await.unwrap();
    let socket = socket(Endpoint::peer(&outbound).unwrap()).await.unwrap();
    let pid = std::process::id();
    let group = text("/proc/self/cgroup", 65_536).await.unwrap();
    let group = PathBuf::from(CGROUP_ROOT).join(
        group
            .lines()
            .find_map(|line| line.strip_prefix("0::/"))
            .unwrap(),
    );
    let actual = start("/proc/self").await.unwrap();
    assert_eq!(
        owns(pid, &group, socket.inode).await.unwrap().as_deref(),
        Some(actual.as_str())
    );
    assert_eq!(
        owns(pid, &group.join("unrelated-model-group"), socket.inode)
            .await
            .unwrap(),
        None
    );
    let unrelated = RuntimeTree::Cgroup(group.join("unrelated-model-group"));
    assert!(!super::super::runtime(&outbound, &unrelated).await);
}

#[tokio::test]
async fn the_ipv6_endpoint_can_be_read_without_confusing_the_two_directions() {
    let Ok(listener) = TcpListener::bind((Ipv6Addr::LOCALHOST, 0)).await else {
        return;
    };
    let outbound = TcpStream::connect(listener.local_addr().unwrap())
        .await
        .unwrap();
    let (inbound, _) = listener.accept().await.unwrap();
    let actual = socket(Endpoint::peer(&outbound).unwrap()).await.unwrap();
    let other = socket(Endpoint::peer(&inbound).unwrap()).await.unwrap();
    assert_ne!(actual.inode, other.inode);
}
