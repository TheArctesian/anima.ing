use super::*;

fn question() -> Question {
    Question {
        model: "gpt-x".into(),
        effort: json!("low"),
        system: "Chat.",
        history: vec![json!({"type": "message", "role": "user"})],
    }
}

/// Stands in for Codex: it answers each call from `account` and `servers`, then says `said`.
async fn hear(account: Value, said: Vec<Value>) -> (Result<(), Refusal>, String, Vec<Value>) {
    let (ours, theirs) = tokio::io::duplex(1 << 16);
    let codex = tokio::spawn(async move {
        let (read, mut write) = tokio::io::split(theirs);
        let mut lines = BufReader::new(read).lines();
        let mut calls = Vec::new();
        while let Ok(Some(line)) = lines.next_line().await {
            let call: Value = serde_json::from_str(&line).expect("one JSON line");
            let result = match call["method"].as_str() {
                Some("initialized") => continue,
                Some("account/read") => json!({"account": account}),
                Some("config/read") => {
                    json!({"config": {"mcp_servers": {"a.b": {"command": "x"}}}})
                }
                Some("thread/start") => json!({"thread": {"id": "t"}}),
                _ => json!({}),
            };
            let mut answer = format!("{}\n", json!({"id": call["id"], "result": result}));
            let turn = call["method"] == "turn/start";
            calls.push(call);
            if turn {
                for line in &said {
                    answer.push_str(&line.to_string());
                    answer.push('\n');
                }
            }
            let _written = write.write_all(answer.as_bytes()).await;
            if turn {
                break;
            }
        }
        calls
    });
    let (read, write) = tokio::io::split(ours);
    let heard = std::sync::Mutex::new(String::new());
    let wire = Wire::new(write, read);
    let result = wire
        .answer(question(), |text| {
            heard.lock().expect("one writer").push_str(&text);
            true
        })
        .await;
    let calls = codex.await.expect("the stand-in");
    (result, heard.into_inner().expect("one reader"), calls)
}

fn chatgpt() -> Value {
    json!({"type": "chatgpt"})
}

fn item(method: &str, kind: &str) -> Value {
    json!({"method": method, "params": {"item": {"type": kind}}})
}

fn delta(text: &str) -> Value {
    json!({"method": "item/agentMessage/delta", "params": {"delta": text}})
}

fn ended(status: &str, error: &str) -> Value {
    json!({"method": "turn/completed", "params": {"turn": {"status": status, "error": {"codexErrorInfo": error}}}})
}

#[tokio::test]
async fn chat_039_the_thread_has_no_access_and_the_messages_are_history() {
    let said = vec![
        item("item/started", "reasoning"),
        item("item/started", "agentMessage"),
        delta("Hel"),
        delta("lo"),
        item("item/completed", "agentMessage"),
        ended("completed", ""),
    ];
    let (result, text, calls) = hear(chatgpt(), said).await;
    assert_eq!((result, text.as_str()), (Ok(()), "Hello"));
    let sent = |method: &str| {
        let call = calls.iter().find(|call| call["method"] == method);
        call.expect(method)["params"].clone()
    };
    let start = sent("thread/start");
    assert_eq!(start["environments"], json!([]));
    assert_eq!(start["ephemeral"], true);
    assert_eq!(
        start["config"]["mcp_servers"],
        json!({"a.b": {"enabled": false}})
    );
    assert_eq!(
        sent("thread/inject_items")["items"],
        json!(question().history)
    );
    // Text in the turn itself is a prompt, in which Codex opens skills.
    assert_eq!(sent("turn/start")["input"], json!([]));
}

#[tokio::test]
async fn chat_039_nothing_is_sent_without_the_chatgpt_sign_in() {
    for (account, refusal) in [
        (Value::Null, SIGNED_OUT),
        (json!({"type": "apiKey"}), NOT_PLAIN),
    ] {
        let (result, _, calls) = hear(account, vec![]).await;
        assert_eq!(result, Err(refusal));
        assert!(!calls.iter().any(|call| call["method"] == "thread/start"));
    }
}

#[tokio::test]
async fn chat_039_a_step_with_a_tool_stops_the_answer() {
    let asks = json!({"id": 7, "method": "item/commandExecution/requestApproval", "params": {}});
    let server = json!({"method": "mcpServer/startupStatus/updated", "params": {}});
    for step in [
        item("item/started", "commandExecution"),
        item("item/started", "imageView"),
        asks,
        server,
    ] {
        let (result, text, _) = hear(chatgpt(), vec![step, delta("Hi")]).await;
        assert_eq!((result, text.as_str()), (Err(NOT_PLAIN), ""));
    }
}

#[tokio::test]
async fn chat_039_a_broken_answer_is_a_failure_and_two_messages_are_two_paragraphs() {
    let start = || item("item/started", "agentMessage");
    let stop = || item("item/completed", "agentMessage");
    let again = vec![
        start(),
        delta("Two words"),
        start(),
        delta("Two words"),
        stop(),
    ];
    assert_eq!(hear(chatgpt(), again).await.0, Err(FAILED));
    let two = vec![
        start(),
        delta("One"),
        stop(),
        start(),
        delta("Two"),
        stop(),
        ended("completed", ""),
    ];
    let (result, text, _) = hear(chatgpt(), two).await;
    assert_eq!((result, text.as_str()), (Ok(()), "One\n\nTwo"));
    for (error, refusal) in [
        ("usageLimitExceeded", LIMIT),
        ("unauthorized", SIGNED_OUT),
        ("serverOverloaded", FAILED),
    ] {
        let (result, _, _) = hear(chatgpt(), vec![ended("failed", error)]).await;
        assert_eq!(result, Err(refusal));
    }
    // Codex ends with no last word.
    assert_eq!(
        hear(chatgpt(), vec![start(), delta("Hi")]).await.0,
        Err(FAILED)
    );
}
