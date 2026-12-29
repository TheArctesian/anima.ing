use super::*;

#[tokio::test]
async fn device_map_direct_push_advertises_estimates_and_reads_the_grant() {
    let hub = FakeHub::start().await;
    hub.queue_push([Reply::json(200, r#"{"requestEstimate":true}"#)]);
    let client = HubClient::new(hub.url.clone(), TIMEOUT).expect("a client");
    let answer = client.push(&token(), &batch()).await;
    assert!(hub.seen("push")[0].estimate);
    assert!(
        matches!(answer, Answer::Accepted(Some(reply)) if reply.request_estimate == Some(true))
    );
}
