use std::net::Ipv4Addr;

use tokio::net::{TcpListener, TcpStream};

use super::same_user;

#[tokio::test]
async fn both_directions_of_an_exact_loopback_connection_have_the_current_uid() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let outbound = TcpStream::connect(listener.local_addr().unwrap())
        .await
        .unwrap();
    let (inbound, _) = listener.accept().await.unwrap();
    assert!(same_user(&inbound).await);
    assert!(same_user(&outbound).await);
}
