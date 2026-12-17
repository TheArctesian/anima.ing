use super::*;
#[test]
fn local_agent_requires_the_exact_structured_tool_call() {
    let mut reply = json!({"stop_reason":"tool_use","content":[{"id":"a","type":"tool_use","name":"record_number","input":{"value":7}}]});
    assert!(tool_answer(&reply));
    reply["content"][0]["input"]["value"] = json!("7");
    assert!(!tool_answer(&reply));
    assert!(!tool_answer(&json!({"content":"record_number(7)"})));
}

#[tokio::test]
async fn local_agent_rejects_a_foreign_thread_before_inference() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let origin = Origin::parse("http://127.0.0.1:1").unwrap();
    let (tx, model) = watch::channel("fixture".to_owned());
    let agent = Agent {
        origin,
        responses: false,
        model,
        pinned: Mutex::new(None),
        requests: listener::requests::Requests::default(),
        budget: Semaphore::new(1024),
        port,
        token: "first-thread".to_owned(),
    };
    let lease = LocalAgent(tokio::spawn(agent.listen(listener)), tx);
    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(8))
        .build()
        .unwrap();
    let request = || client.post(format!("http://127.0.0.1:{port}/v1/messages?beta=true"));
    let foreign = request().bearer_auth("other-thread").send().await.unwrap();
    assert_eq!(foreign.status(), hyper::StatusCode::UNAUTHORIZED);
    let web = request()
        .bearer_auth("first-thread")
        .header("origin", "https://example.invalid")
        .send()
        .await
        .unwrap();
    assert_eq!(web.status(), hyper::StatusCode::FORBIDDEN);
    let invalid = request()
        .bearer_auth("first-thread")
        .body("bad")
        .send()
        .await
        .unwrap();
    assert_eq!(invalid.status(), hyper::StatusCode::BAD_REQUEST);
    lease.close();
}

#[test]
fn local_agent_codex_needs_a_single_typed_call() {
    let mut reply = json!({"status":"completed","output":[{"type":"function_call","call_id":"one","name":"record_number","arguments":"{\"value\":7}"}]});
    assert!(probe::valid(&reply));
    reply["output"][0]["arguments"] = json!("{}");
    assert!(!probe::valid(&reply));
    assert!(!probe::valid(&json!({"output_text":"record_number(7)"})));
}

#[test]
fn local_agent_runtime_has_no_user_supplied_address() {
    assert_eq!(
        direct::target("@ollama/gemma4:26b"),
        Some((11434, "gemma4:26b"))
    );
    assert_eq!(
        direct::target("@lmstudio/lab/model"),
        Some((1234, "lab/model"))
    );
    assert_eq!(direct::target("http://example.test/model"), None);
    assert_eq!(direct::target("lab/qwen"), None);
}

#[tokio::test]
#[ignore = "needs Ollama with gemma4:26b installed"]
async fn local_agent_real_private_responses() {
    let origin = Origin::parse("http://127.0.0.1:1").unwrap();
    let (lease, port) =
        LocalAgent::bind(origin, "@ollama/gemma4:26b".into(), "fixture".into(), true)
            .await
            .unwrap();
    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(120))
        .build()
        .unwrap();
    let call = || {
        client
            .post(format!("http://127.0.0.1:{port}/v1/responses"))
            .bearer_auth("fixture")
            .body(probe::request().to_string())
            .send()
    };
    let result = call().await.unwrap();
    assert!(result.status().is_success());
    assert!(probe::valid(
        &serde_json::from_slice(&result.bytes().await.unwrap()).unwrap()
    ));
    assert!(lease.select("@ollama/anima-nonexistent:missing".into()));
    assert!(!call().await.unwrap().status().is_success());
}

#[tokio::test]
async fn local_agent_malformed_ids_never_open_a_registered_route() {
    let origin = Origin::parse("http://127.0.0.1:1").unwrap();
    for id in [
        "@local",
        "@local/0/fixture",
        "@local/8080/",
        "@ollama/",
        "@lmstudio/",
    ] {
        let result = check(origin.clone(), id.to_owned(), true).await;
        assert_eq!(
            result.unwrap_err().to_string(),
            Refusal::UNSUPPORTED.message
        );
        let message = chat::ChatMessage {
            role: chat::ChatRole::User,
            content: "hello".to_owned(),
        };
        let result = chat::send(origin.clone(), id.to_owned(), vec![message], |_| true).await;
        assert_eq!(
            result.unwrap_err().to_string(),
            Refusal::UNSUPPORTED.message
        );
    }
}
