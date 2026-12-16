use super::*;

#[test]
fn queue_full_names_the_retry_delay() {
    let response = refusal(Refusal::QUEUE_FULL, false);
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(response.headers()["retry-after"], "5");
}

#[tokio::test]
async fn authenticated_cancel_during_cold_load_does_not_forward_a_prompt() {
    let local = local_chat().await;
    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(15))
        .build()
        .unwrap();
    let base = format!("http://127.0.0.1:{}", local.port);
    let id = Uuid::new_v4();
    let url = format!("{base}/anima/v1/requests/{id}");
    let caller = chat_request(&client, &base).header("Anima-Request", id.to_string());
    let pending = tokio::spawn(caller.send());
    let loading = timeout(Duration::from_secs(10), async {
        loop {
            let reply = client
                .get(&url)
                .bearer_auth(ROUTER_KEY)
                .send()
                .await
                .unwrap();
            let status = serde_json::from_str::<Value>(&reply.text().await.unwrap()).unwrap();
            if status["stage"] == "loading" {
                break status;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(loading["id"], json!(id));
    let denied = client.delete(&url).send().await.unwrap();
    assert_eq!(denied.status(), StatusCode::UNAUTHORIZED);
    let cancelled = client
        .delete(&url)
        .bearer_auth(ROUTER_KEY)
        .send()
        .await
        .unwrap();
    let result = serde_json::from_str::<Value>(&cancelled.text().await.unwrap()).unwrap();
    assert_eq!(result["stage"], "cancelled");
    let original = pending.await.unwrap().unwrap();
    assert_eq!(original.status(), StatusCode::CONFLICT);
    let duplicate = chat_request(&client, &base)
        .header("Anima-Request", id.to_string())
        .send()
        .await
        .unwrap();
    assert_eq!(duplicate.status(), StatusCode::CONFLICT);
    assert_eq!(local.fixture.routes.load(Ordering::SeqCst), 1);
}
