use super::{Computer, FakeHub, ask, device, now};
use crate::{keys::keeper::Asking, screen_sharing::ScreenSharing};
use daemon_core::wire::DaemonToken;
use uuid::Uuid;

#[tokio::test]
async fn local_choice_refuses_remote_setup_once_without_starting_krfb() {
    let computer = Computer::new(true, 0);
    let home = computer.home();
    home.ensure().unwrap();
    std::fs::write(home.dir().join("wayvnc-selected"), b"local consent\n").unwrap();
    let (hub, client) =
        FakeHub::start_status(true, axum::http::StatusCode::SERVICE_UNAVAILABLE).await;
    let token = DaemonToken::from_random([1; 32]);
    let asking = Asking {
        hub: &client,
        token: &token,
        device: device(),
    };
    let mut sharing = ScreenSharing::open(&home, Some(computer.host()));
    let request = Uuid::from_u128(42);
    sharing.follow(&asking, Some(ask(request)), now()).await;
    sharing.follow(&asking, Some(ask(request)), now()).await;
    sharing.follow(&asking, Some(ask(request)), now()).await;
    let expected = serde_json::json!({"device": device(), "request": request, "outcome": "failed"});
    assert_eq!(
        hub.bodies(),
        vec![expected.clone(), expected],
        "failed reports retry without repeating setup"
    );
    assert!(
        computer.calls().is_empty(),
        "remote setup must not start krfb after local choice"
    );
}
