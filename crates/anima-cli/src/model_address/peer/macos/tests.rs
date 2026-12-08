use std::net::Ipv4Addr;

use tokio::net::{TcpListener, TcpStream};
use tokio::process::Command;

use super::{Endpoint, Owner, RuntimeTree, found, output};
use crate::model_address::peer::{RuntimeProcess, runtime};

#[test]
fn exact_reverse_tuple_refuses_an_ambiguous_or_unattributed_socket() {
    let endpoint = Endpoint {
        local: "[::1]:7472".parse().unwrap(),
        remote: "[::1]:49152".parse().unwrap(),
    };
    let other = "p12\nu501\nf9\nn[::1]:49152->[::1]:7472\nTST=ESTABLISHED\n";
    let exact = "p14\nu501\nf10\nn[::1]:7472->[::1]:49152\nTST=ESTABLISHED\n";
    assert_eq!(found(other, endpoint), None);
    assert_eq!(
        found(&format!("{other}{exact}"), endpoint),
        Some(Owner { pid: 14, uid: 501 })
    );
    assert_eq!(found(&format!("{exact}{exact}"), endpoint), None);
    assert_eq!(found(&exact.replace("u501\n", ""), endpoint), None);
}

#[tokio::test]
async fn the_live_server_requires_its_recorded_process_and_current_start() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let outbound = TcpStream::connect(listener.local_addr().unwrap())
        .await
        .unwrap();
    let (_server, _) = listener.accept().await.unwrap();
    let pid = std::process::id();
    let mut ps = Command::new("/bin/ps");
    ps.args(["-o", "lstart=", "-p", &pid.to_string()]);
    let started = output(ps).await.unwrap();
    let actual = RuntimeTree::Processes(vec![RuntimeProcess { pid, started }]);
    let stale = RuntimeTree::Processes(vec![RuntimeProcess {
        pid,
        started: "different start".to_owned(),
    }]);
    assert!(!runtime(&outbound, &stale).await);
    assert!(runtime(&outbound, &actual).await);
}
