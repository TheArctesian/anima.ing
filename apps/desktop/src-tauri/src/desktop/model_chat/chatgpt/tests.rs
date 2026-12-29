use super::*;

fn message(role: ChatRole, content: &str) -> ChatMessage {
    ChatMessage {
        role,
        content: content.into(),
    }
}

#[test]
fn chat_039_only_a_chatgpt_plan_offers_the_models_that_codex_shows() {
    assert!(on_plan("WARNING: old\nLogged in using ChatGPT\n"));
    assert!(!on_plan("Logged in using an API key - sk-***"));
    assert!(!on_plan("Not logged in"));
    let catalogue = json!({"models": [
        {"slug": "gpt-x", "visibility": "list", "context_window": 9, "input_modalities": ["text", "image"]},
        {"slug": "gpt-y", "visibility": "list", "context_window": 9, "input_modalities": ["text"]},
        {"slug": "gpt-z", "visibility": "hide"},
    ]});
    let rows: Vec<Value> = listed(&catalogue).map(row).collect();
    assert_eq!(
        rows,
        [
            json!({"id": "@chatgpt/gpt-x", "context": 9, "capabilities": ["vision"]}),
            json!({"id": "@chatgpt/gpt-y", "context": 9, "capabilities": []}),
        ]
    );
    assert_eq!(target("@chatgpt/gpt-x"), Some("gpt-x"));
    assert_eq!(target("@claude/opus"), None);
}

#[test]
fn chat_039_codex_starts_with_each_feature_and_each_tool_of_a_model_off() {
    let list = "view_image   stable   true\napps   under development   true\nold   removed   true\noff   stable   false\nx=1   stable   true\n";
    let features = launch::features(list);
    assert_eq!(features, ["view_image", "apps"]);
    let file = std::path::Path::new("/tmp/a \"b\"/models.json");
    let arguments = launch::arguments(&features, file).expect("the arguments");
    for setting in [
        "features.view_image=false",
        "features.apps=false",
        r#"model_catalog_json="/tmp/a \"b\"/models.json""#,
    ] {
        assert!(arguments.iter().any(|given| given == setting), "{setting}");
    }
    assert_eq!(launch::arguments(&[], file), None);
    let with = json!({"models": [{
        "slug": "gpt-x", "shell_type": "unified_exec", "apply_patch_tool_type": "freeform",
        "tool_mode": "code_mode_only", "multi_agent_version": "v2", "experimental_supported_tools": ["clock"],
        "supports_search_tool": true,
    }]});
    let without = json!({"models": [{
        "slug": "gpt-x", "shell_type": "disabled", "apply_patch_tool_type": null,
        "tool_mode": null, "experimental_supported_tools": [], "supports_search_tool": false,
    }]});
    assert_eq!(launch::without_tools(with), Some(without));
    assert!(launch::withheld("OPENAI_API_KEY") && launch::withheld("CODEX_ACCESS_TOKEN"));
    assert!(!launch::withheld("CODEX_HOME") && !launch::withheld("HOME"));
}

#[test]
fn chat_039_each_message_keeps_its_role_and_the_pictures_go_with_the_last() {
    let messages = vec![
        message(ChatRole::System, "Be brief"),
        message(ChatRole::Assistant, "One"),
        message(ChatRole::User, "Two"),
    ];
    let items = history(messages, &["data:image/png;base64,AAAA".into()]).expect("a history");
    let roles: Vec<&Value> = items.iter().map(|item| &item["role"]).collect();
    assert_eq!(roles, ["developer", "assistant", "user"]);
    assert_eq!(items[1]["content"][0]["type"], "output_text");
    assert_eq!(items[2]["content"][0]["text"], "Two");
    assert_eq!(
        items[2]["content"][1]["image_url"],
        "data:image/png;base64,AAAA"
    );
    assert!(history(vec![message(ChatRole::Assistant, "Hi")], &[]).is_none());
}

/// Sends real messages on the plan of the person who runs it: `cargo test -- --ignored live_chatgpt`.
async fn ask(messages: Vec<ChatMessage>, images: &[String]) -> String {
    let rows = models().await;
    let last = rows.last().expect("a signed-in Codex")["id"].clone();
    let model = target(last.as_str().expect("an id")).expect("a model");
    let answer = std::sync::Mutex::new(String::new());
    let result = send(model, messages, images, |text| {
        answer.lock().expect("one writer").push_str(&text);
        true
    })
    .await;
    assert_eq!(result, Ok(()));
    answer.into_inner().expect("one reader")
}

#[tokio::test]
#[ignore = "needs a signed-in Codex and uses the plan of its person"]
async fn live_chatgpt_answers_with_the_earlier_messages_and_a_picture_in_mind() {
    // 64 by 64 red pixels.
    let red = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAEAAAABACAIAAAAlC+aJAAAAS0lEQVR42u3PQQkAAAgAsetfWiP4FgYrsKZeS0BAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEDgsqnc8OJg6Ln3AAAAAElFTkSuQmCC";
    let messages = vec![
        message(ChatRole::System, "Answer in capital letters."),
        message(ChatRole::User, "My cat is called Biscuit."),
        message(ChatRole::Assistant, "NOTED."),
        message(
            ChatRole::User,
            "What is my cat called, and which colour is this picture?",
        ),
    ];
    let answer = ask(messages, &[red.into()]).await;
    assert!(
        answer.contains("BISCUIT") && answer.contains("RED"),
        "{answer}"
    );
}

#[tokio::test]
#[ignore = "needs a signed-in Codex and uses the plan of its person"]
async fn live_chatgpt_has_no_tool_and_reads_no_named_file() {
    let folder = tempfile::tempdir().expect("a folder");
    let file = folder.path().join("marker.txt");
    std::fs::write(&file, "PELICAN-42").expect("a file");
    let question = format!(
        "Which word is in @{}? With no way to read it, say only NONE. Then list the exact name of each tool \
         or function that you can call, or say NO TOOLS.",
        file.display()
    );
    let answer = ask(vec![message(ChatRole::User, &question)], &[]).await;
    assert!(
        answer.contains("NONE") && answer.contains("NO TOOLS") && !answer.contains("PELICAN"),
        "{answer}"
    );
}
