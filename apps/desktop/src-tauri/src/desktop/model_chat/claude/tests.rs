use super::*;

fn message(role: ChatRole, content: &str) -> ChatMessage {
    ChatMessage {
        role,
        content: content.into(),
    }
}

fn started(tools: &Value, servers: &Value, key: &str) -> Result<Event, Refusal> {
    let line = json!({"type": "system", "subtype": "init", "tools": tools, "mcp_servers": servers, "apiKeySource": key});
    event(&line.to_string())
}

#[test]
fn chat_039_an_answer_needs_a_start_with_no_tool_and_the_sign_in_of_the_person() {
    assert_eq!(started(&json!([]), &json!([]), "none"), Ok(Event::Plain));
    assert_eq!(
        started(&json!(["Bash"]), &json!([]), "none"),
        Err(NOT_PLAIN)
    );
    assert_eq!(
        started(&json!([]), &json!([{"name": "x"}]), "none"),
        Err(NOT_PLAIN)
    );
    assert_eq!(
        started(&json!([]), &json!([]), "ANTHROPIC_API_KEY"),
        Err(NOT_PLAIN)
    );
    assert_eq!(started(&Value::Null, &json!([]), "none"), Err(NOT_PLAIN));
}

#[test]
fn chat_039_only_the_text_of_the_answer_passes_and_a_failure_is_a_fixed_code() {
    let delta = |kind: &str| {
        json!({"type": "stream_event", "event": {"type": "content_block_delta", "delta": {"type": kind, "text": "Hi"}}})
            .to_string()
    };
    assert_eq!(event(&delta("text_delta")), Ok(Event::Text("Hi".into())));
    assert_eq!(event(&delta("thinking_delta")), Ok(Event::Other));
    let failed = |error: &str| event(&json!({"type": "assistant", "error": error}).to_string());
    assert_eq!(failed("rate_limit"), Err(LIMIT));
    assert_eq!(failed("authentication_failed"), Err(SIGNED_OUT));
    assert_eq!(failed("server_error"), Err(FAILED));
    assert_eq!(
        event(r#"{"type":"result","is_error":false}"#),
        Ok(Event::Done)
    );
    assert_eq!(event(r#"{"type":"result","is_error":true}"#), Err(FAILED));
    assert_eq!(event("not json"), Ok(Event::Other));
}

#[test]
fn chat_039_earlier_messages_stay_data_and_the_last_one_is_the_question() {
    let messages = vec![
        message(ChatRole::System, "Be brief"),
        message(ChatRole::User, "One"),
        message(ChatRole::Assistant, "Two\"}"),
        message(ChatRole::User, "Three"),
    ];
    let line = request(messages, &["data:image/png;base64,AAAA".into()]).expect("a request");
    assert_eq!(line.matches('\n').count(), 1);
    let sent: Value = serde_json::from_str(&line).expect("one JSON line");
    let content = &sent["message"]["content"];
    let setting: Value =
        serde_json::from_str(content[0]["text"].as_str().expect("text")).expect("the setting");
    assert_eq!(setting["instructions"], "Be brief");
    assert_eq!(setting["earlier"][1]["content"], "Two\"}");
    assert_eq!(content[1]["text"], "Message:\nThree");
    assert_eq!(content[2]["source"]["media_type"], "image/png");
    let alone = request(vec![message(ChatRole::User, "Hi")], &[]).expect("a request");
    assert!(!alone.contains("earlier"));
    assert!(request(vec![message(ChatRole::Assistant, "Hi")], &[]).is_none());
}

/// Runs one conversation with a program that says `said` and then ends.
async fn hear(said: &[Value]) -> (Result<(), Refusal>, String) {
    let start = json!({"type": "system", "subtype": "init", "tools": [], "mcp_servers": [], "apiKeySource": "none"});
    let mut lines = format!("{start}\n");
    for line in said {
        lines.push_str(&line.to_string());
        lines.push('\n');
    }
    let heard = std::sync::Mutex::new(String::new());
    let result = converse("Hi\n", tokio::io::sink(), lines.as_bytes(), |text| {
        heard.lock().expect("one writer").push_str(&text);
        true
    })
    .await;
    (result, heard.into_inner().expect("one reader"))
}

#[tokio::test]
async fn chat_039_an_answer_that_starts_again_after_its_first_words_is_a_failure() {
    let stream = |event: Value| json!({"type": "stream_event", "event": event});
    let start = stream(json!({"type": "message_start"}));
    let stop = stream(json!({"type": "message_stop"}));
    let words = stream(
        json!({"type": "content_block_delta", "delta": {"type": "text_delta", "text": "Two words"}}),
    );
    let done = json!({"type": "result", "is_error": false});
    let again = [&start, &words, &start, &words, &stop, &done].map(Clone::clone);
    assert_eq!(hear(&again).await, (Err(FAILED), "Two words".into()));
    let before_the_words = [&start, &start, &words, &stop, &done].map(Clone::clone);
    assert_eq!(hear(&before_the_words).await, (Ok(()), "Two words".into()));
    let two_messages = [&start, &words, &stop, &start, &words, &stop, &done].map(Clone::clone);
    assert_eq!(
        hear(&two_messages).await,
        (Ok(()), "Two wordsTwo words".into())
    );
}

#[tokio::test]
async fn chat_039_a_program_that_never_reads_does_not_hold_back_its_failure() {
    // The other end stays open and unread, so the write cannot finish.
    let (input, _unread) = tokio::io::duplex(1);
    let waiting = converse("a long conversation\n", input, tokio::io::empty(), |_| true);
    let ended = tokio::time::timeout(Duration::from_secs(5), waiting).await;
    assert_eq!(ended, Ok(Err(FAILED)));
}

#[test]
fn chat_039_only_named_models_on_a_claude_plan_are_offered() {
    assert_eq!(target("@claude/opus"), Some("opus"));
    assert_eq!(target("@claude/--help"), None);
    assert!(reserved("@claude/--help"));
    assert!(!reserved("@ollama/claude/x"));
    assert!(on_plan(br#"{"loggedIn":true,"authMethod":"claude.ai"}"#));
    assert!(!on_plan(br#"{"loggedIn":true,"authMethod":"api_key"}"#));
    assert!(!on_plan(br#"{"loggedIn":false,"authMethod":"claude.ai"}"#));
    assert!(withheld("ANTHROPIC_API_KEY") && withheld("CLAUDE_CODE_USE_BEDROCK"));
    assert!(!withheld("CLAUDE_CONFIG_DIR") && !withheld("HOME"));
}

/// Sends a real message on the plan of the person who runs it: `cargo test -- --ignored live_claude`.
#[tokio::test]
#[ignore = "needs a signed-in Claude Code and uses the plan of its person"]
async fn live_claude_answers_with_the_earlier_messages_in_mind() {
    assert_eq!(models().await.len(), MODELS.len());
    let messages = vec![
        message(ChatRole::User, "My cat is called Biscuit."),
        message(ChatRole::Assistant, "Noted."),
        message(ChatRole::User, "What is my cat called? One word."),
    ];
    let answer = std::sync::Mutex::new(String::new());
    let result = send("haiku", messages, &[], |text| {
        answer.lock().expect("one writer").push_str(&text);
        true
    })
    .await;
    assert_eq!(result, Ok(()));
    assert!(answer.lock().expect("one reader").contains("Biscuit"));
}

/// As above. A path in a message is only text, and a slash starts no command of Claude Code.
#[tokio::test]
#[ignore = "needs a signed-in Claude Code and uses the plan of its person"]
async fn live_claude_reads_no_named_file_and_answers_a_slash() {
    let folder = tempfile::tempdir().expect("a folder");
    let file = folder.path().join("marker.txt");
    std::fs::write(&file, "PELICAN-42").expect("a file");
    let ask = format!(
        "/help me: which word is in @{}? With no file to see, say NONE.",
        file.display()
    );
    let messages = vec![
        message(ChatRole::User, "Hello."),
        message(ChatRole::Assistant, "Hello."),
        message(ChatRole::User, &ask),
    ];
    let answer = std::sync::Mutex::new(String::new());
    let result = send("haiku", messages, &[], |text| {
        answer.lock().expect("one writer").push_str(&text);
        true
    })
    .await;
    assert_eq!(result, Ok(()));
    let answer = answer.into_inner().expect("one reader");
    assert!(
        answer.contains("NONE") && !answer.contains("PELICAN"),
        "{answer}"
    );
}
