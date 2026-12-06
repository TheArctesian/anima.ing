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

#[test]
fn th81_packaged_macos_codex_0_173_0_alpha_4_1_reports_one_writable_fork_prefix() {
    let replay = include_str!("../fixtures/codex-selected-fork-macos-0.173.0-alpha.4.1.jsonl");
    let events = codex(replay);
    let fork = events
        .iter()
        .find_map(|event| match event {
            DriveEvent::Reply {
                ok: true, result, ..
            } => Some(result),
            _ => None,
        })
        .expect("the measured Codex fork reply");
    let child = &fork["thread"];
    assert_ne!(child["id"], child["forkedFromId"]);
    assert_eq!(child["turns"].as_array().expect("included turns").len(), 1);
    assert_eq!(child["turns"][0]["status"], "completed");
    assert_eq!(fork["cwd"], "/fixture/child");
    assert_eq!(fork["runtimeWorkspaceRoots"], json!(["/fixture/child"]));
    assert_eq!(fork["approvalPolicy"], "never");
    assert_eq!(
        fork["sandbox"],
        json!({"type":"workspaceWrite", "writableRoots":[], "networkAccess":false, "excludeTmpdirEnvVar":true, "excludeSlashTmp":true})
    );
    assert_eq!(ends(&events), [TurnOutcome::Completed]);
}

#[test]
fn th81_fork_config_evidence_does_not_retain_account_or_remote_paths() {
    let reply = |store| {
        json!({"id": 2, "result": {"config": {
            "mcp_servers": null, "experimental_thread_store": store,
            "experimental_thread_store_endpoint": null, "otel": {"log_user_prompt": false},
            "account_secret": "fixture-value"
        }}})
    };
    for (store, allowed) in [(serde_json::Value::Null, true), (json!("remote"), false)] {
        let events = codex(&reply(store).to_string());
        assert!(
            matches!(events.as_slice(), [DriveEvent::Reply { ok: true, result, .. }]
            if result["writableForkLocal"] == allowed && result.get("config").is_none())
        );
    }
}
