//! R-335: `anima key create --permission`.

use crate::kit::fake_hub::FakeHub;

const TOKEN: &str = "login-token-for-key-tests";

#[tokio::test]
async fn r_335_key_create_refuses_a_permission_the_command_does_not_know() {
    let hub = FakeHub::start().await;
    let run = hub
        .operator(TOKEN)
        .run("key create --name x --for user --permission root --expires 30d")
        .await;
    run.exits(2);
    assert!(hub.seen().is_empty());
}
