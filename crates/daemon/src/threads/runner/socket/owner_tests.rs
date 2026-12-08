//! The managed owner ingress cannot be replaced by a process of the runner's uid (OS3-R16).
use std::os::linux::net::SocketAddrExt as _;
use std::os::unix::net::{SocketAddr, UnixStream};

use super::owner::{guard_process, listen};

/// Each test has its own name, and the process ID keeps parallel runs apart.
fn fresh_name(test: &str) -> String {
    format!("ing.anima.test-owner-{}-{test}", std::process::id())
}

#[tokio::test]
async fn os3_r16_an_agent_of_the_runner_uid_cannot_bind_the_held_owner_name() {
    let name = fresh_name("bind");
    let runner = listen(&name).expect("the runner binds the owner name");
    // The agent shares the uid. With a socket file it could unlink and bind again; the name
    // has no file, and a second bind of a held name is refused by the kernel.
    let agent = listen(&name).expect_err("the agent must not take the held name");
    assert_eq!(agent.kind(), std::io::ErrorKind::AddrInUse);
    drop(runner);
}

#[tokio::test]
async fn os3_r16_the_broker_reaches_only_the_process_that_holds_the_name() {
    let name = fresh_name("reach");
    let runner = listen(&name).expect("the runner binds the owner name");
    let address = SocketAddr::from_abstract_name(&name).unwrap();
    let broker = UnixStream::connect_addr(&address).expect("the broker connects by name");
    let (_accepted, _) = runner
        .accept()
        .await
        .expect("the runner accepts the broker");
    broker.set_nonblocking(true).unwrap();
    let broker = tokio::net::UnixStream::from_std(broker).unwrap();
    let server = broker.peer_cred().expect("the broker reads its peer");
    assert_eq!(
        server.pid(),
        Some(std::process::id().cast_signed()),
        "the peer of the broker is the runner process"
    );
}

#[test]
fn os3_r16_the_runner_cannot_be_traced_by_its_own_uid() {
    use rustix::process::{DumpableBehavior, dumpable_behavior};
    guard_process().expect("the runner drops its dumpable flag");
    assert_eq!(dumpable_behavior().unwrap(), DumpableBehavior::NotDumpable);
}
