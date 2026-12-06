use super::*;

const REQUEST: &str = "mutation($input: RequestDeviceLeaseInput!) {
    requestDeviceLease(input: $input) { id generation stage }
}";
const RELEASE: &str = "mutation($id: ID!, $generation: Int!) {
    releaseDeviceLease(id: $id, generation: $generation) { id generation stage }
}";
const LIST_LEASES: &str =
    "{ deviceLeases { id generation stage heldByCaller holder { id kind displayName } } }";

#[sqlx::test(migrations = "./migrations")]
async fn th140_device_key_permission_and_lease_identity_fence_the_k1_queue(pool: PgPool) {
    let (hub, operator) = signed_in(&pool).await;
    let plain = secret(&hub, &operator, "plain writer", "WRITE").await;
    let first = lease_key(&hub, &operator, "device tester").await;
    let other = lease_key(&hub, &operator, "other tester").await;
    let request = json!({"input": {
        "requestId": "118b6a5f-eb7b-489d-9204-90f0dc9cb001",
        "platform": "IOS",
        "kind": "SIMULATOR",
        "runtimeId": "com.apple.CoreSimulator.SimRuntime.iOS-26-0",
        "deviceTypeId": "com.apple.CoreSimulator.SimDeviceType.iPhone-16"
    }});

    let response = hub.post(Some(&plain), REQUEST, request.clone()).await;
    assert_eq!(coded(&response).0, "FORBIDDEN");
    assert_eq!(count(&pool, "devices.device_lease_books").await, 0);

    let response = hub.post(Some(&first), REQUEST, request.clone()).await;
    let receipt = &response["data"]["requestDeviceLease"];
    let lease = receipt["id"].as_str().expect("K1 accepted the request");
    assert_eq!(receipt["generation"], 1);
    let retried = hub.post(Some(&first), REQUEST, request).await;
    assert_eq!(retried["data"]["requestDeviceLease"], *receipt);

    let own = hub.post(Some(&first), LIST_LEASES, json!({})).await;
    assert_eq!(own["data"]["deviceLeases"][0]["stage"], "QUEUED");
    assert_eq!(own["data"]["deviceLeases"][0]["heldByCaller"], true);
    assert!(own["data"]["deviceLeases"][0]["holder"].is_null());
    let foreign = hub.post(Some(&other), LIST_LEASES, json!({})).await;
    assert_eq!(foreign["data"]["deviceLeases"], json!([]));

    let account = hub.post(Some(&operator), LIST_LEASES, json!({})).await;
    assert_eq!(account["data"]["deviceLeases"][0]["heldByCaller"], false);
    let holder = &account["data"]["deviceLeases"][0]["holder"];
    assert!(holder["id"].as_str().is_some());
    assert_eq!(holder["kind"], "API_KEY");
    assert_eq!(holder["displayName"], "device tester");

    let args = json!({"id": lease, "generation": 1});
    let response = hub.post(Some(&other), RELEASE, args.clone()).await;
    assert_eq!(coded(&response).0, "NOT_FOUND");
    let response = hub
        .post(Some(&first), RELEASE, json!({"id": lease, "generation": 2}))
        .await;
    assert_eq!(coded(&response).0, "CONFLICT");
    let released = hub.post(Some(&first), RELEASE, args.clone()).await;
    assert_eq!(released["data"]["releaseDeviceLease"]["stage"], "ENDED");
    assert_eq!(hub.post(Some(&first), RELEASE, args).await, released);
}

async fn lease_key(hub: &Hub, token: &str, name: &str) -> String {
    let mut grant = input(name, "WRITE");
    grant["permissions"] = json!(["DEVICE_LEASE"]);
    create(hub, token, grant).await["data"]["createApiKey"]["secret"]
        .as_str()
        .expect("K1 created a scoped test key")
        .to_owned()
}
