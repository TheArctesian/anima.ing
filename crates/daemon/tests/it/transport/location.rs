use super::{
    Answer, FakeHub, HubClient, Origin, RefusalCode, Reply, TIMEOUT, batch, private_folder, token,
};

#[tokio::test]
async fn k8_estimate_capabilities_survive_a_legacy_reply_and_stay_on_direct_pushes() {
    let hub = FakeHub::start().await;
    let client = HubClient::new(hub.url.clone(), TIMEOUT).expect("direct client");
    hub.queue_push([
        Reply::no_content(),
        Reply::json(200, r#"{"requestEstimate":true}"#),
        Reply::json(200, r#"{"requestEstimate":false}"#),
    ]);
    assert_eq!(
        client.push(&token(), &batch()).await,
        Answer::Accepted(None)
    );
    for requested in [true, false] {
        let Answer::Accepted(Some(reply)) = client.push(&token(), &batch()).await else {
            panic!("expected a successful push");
        };
        assert_eq!(reply.request_estimate, Some(requested));
    }
    let pushes = hub.seen("push");
    assert_eq!(pushes.len(), 3);
    for push in pushes {
        assert_eq!(push.estimate.expect("estimate capability"), "1");
        assert_eq!(push.location_network.expect("network capability"), "1");
    }
    assert!(matches!(
        client.renew(&token(), None).await,
        Answer::Refused(RefusalCode::Unavailable)
    ));
    let renewals = hub.seen("renew");
    assert_eq!(renewals.len(), 1);
    assert!(renewals[0].estimate.is_none());
    assert!(renewals[0].location_network.is_none());
}

/// R-172, SF-004, R-317: a daemon enrolled at a port of the link pushes through its own socket.
#[tokio::test]
async fn k8_1_a_daemon_with_the_old_link_origin_pushes_by_its_socket_and_sends_nothing_to_the_port()
{
    let on_the_port = FakeHub::start().await;
    let old = Origin::parse_kept(on_the_port.url.as_str().trim_end_matches('/'))
        .expect("a stored old link origin");
    let folder = private_folder();
    let own_socket = folder.path().join("link.sock");
    let behind_the_link = FakeHub::behind_socket(&own_socket);

    let client = HubClient::reaching(old.reach(), &own_socket, TIMEOUT).expect("a client");
    assert_eq!(
        client.push(&token(), &batch()).await,
        Answer::Accepted(None)
    );
    let pushes = behind_the_link.seen("push");
    assert_eq!(pushes.len(), 1);
    assert_eq!(
        pushes[0].estimate.as_ref().expect("estimate capability"),
        "1"
    );
    assert_eq!(pushes[0].body["device"], batch().device.to_string());
    assert!(
        pushes[0]
            .bearer
            .as_deref()
            .is_some_and(|v| v == token().expose())
    );
    assert!(
        on_the_port.seen("push").is_empty(),
        "the token went to a TCP port"
    );
}
