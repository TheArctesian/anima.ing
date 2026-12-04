use super::*;

#[test]
fn th81_only_a_completed_codex_turn_is_a_side_chat_anchor() {
    for (status, expected) in [
        ("completed", Some("old-turn")),
        ("failed", None),
        ("interrupted", None),
    ] {
        let event = json!({"method": "turn/completed", "params": {"turn": {"id": "old-turn", "status": status}}});
        let events = codex(&event.to_string());
        assert!(matches!(
            events.last(),
            Some(DriveEvent::TurnEnded { source_turn, .. }) if source_turn.as_deref() == expected
        ));
    }
}

#[test]
fn th81_fork_request_pins_the_exact_turn_and_disallows_permission_escalation() {
    let model = Model::new("test-model").expect("model");
    let source = CodexTurn {
        thread: "parent",
        turn: "selected",
    };
    let wire = line(&CodexInput::side_chat(
        1,
        source,
        &PathBuf::from("/w"),
        &model,
    ));
    assert_eq!(wire["method"], "thread/fork");
    assert_eq!(
        wire["params"],
        json!({
            "threadId": "parent", "lastTurnId": "selected", "cwd": "/w",
            "sandbox": "read-only", "approvalPolicy": "never", "model": "test-model",
            "config": {
                "features": {
                    "goals": false, "hooks": false, "plugins": false, "apps": false,
                    "browser_use": false, "computer_use": false,
                    "skill_mcp_dependency_install": false
                },
                "projects": {"/w": {"trust_level": "untrusted"}, "/": {"trust_level": "untrusted"}},
                "notify": [],
                    "web_search": "disabled",
                "browser_use": {"enabled": false},
                "computer_use": {"enabled": false}
            }
        })
    );
}
