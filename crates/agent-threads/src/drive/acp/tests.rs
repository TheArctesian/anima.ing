use super::*;
use crate::drive::{Answer, DriveEvent, Effort, Launch, Mode, Program, SessionStart};
use serde_json::json;

#[test]
fn th119_only_the_one_time_permission_option_can_be_allowed() {
    let frame = json!({"jsonrpc":"2.0","id":"permission-1","method":"session/request_permission","params":{
        "toolCall":{"title":"Write file","kind":"edit","rawInput":{"path":"file.txt","content":"hello"}},
        "options":[{"optionId":"once-7","kind":"allow_once"},{"optionId":"forever-8","kind":"allow_always"}]
    }});
    let DriveEvent::Request(request) = GROK.read(frame.to_string().as_bytes()).remove(0) else {
        panic!("permission")
    };
    let allowed: serde_json::Value =
        serde_json::from_str(&GROK.answer(&request, &Answer::Allow).expect("allow once"))
            .expect("JSON");
    assert_eq!(
        allowed["result"]["outcome"],
        json!({"outcome":"selected","optionId":"once-7"})
    );
    assert!(
        GROK.answer(&request, &Answer::AllowForSession { rule: 0 })
            .is_err()
    );
    let denied: serde_json::Value = serde_json::from_str(
        &GROK
            .answer(
                &request,
                &Answer::Deny {
                    message: "No".into(),
                },
            )
            .expect("deny"),
    )
    .expect("JSON");
    assert_eq!(denied["result"]["outcome"]["outcome"], "cancelled");
}

#[test]
fn th119_unknown_client_requests_fail_closed_and_bad_frames_never_execute() {
    for line in [
        r#"{"jsonrpc":"2.0","id":9,"method":"fs/write_text_file","params":{"path":"/tmp/no"}}"#,
        "invalid",
    ] {
        assert!(matches!(
            GROK.read(line.as_bytes()).as_slice(),
            [DriveEvent::Unknown {
                stops_turn: true,
                ..
            }]
        ));
    }
    let launch = |mode| Launch {
        program: Program::Grok,
        path: "/usr/bin/grok".into(),
        mode,
        model: None,
        effort: None,
        session: SessionStart::New(uuid::Uuid::nil()),
        mcp_config: None,
    };
    assert!(launch(Mode::Plan).invocation().is_err());
    assert!(launch(Mode::AcceptEdits).invocation().is_err());
    let params: serde_json::Value =
        serde_json::from_str(&GROK.new_session("/work", Mode::Ask).expect("Ask")).expect("JSON");
    assert_eq!(
        params["params"]["_meta"],
        json!({"yoloMode":false,"autoMode":false})
    );
}

#[test]
fn th119_models_and_effort_are_discovered_without_inventing_choices() {
    let state = json!({"currentModelId":"grok-future","availableModels":[
        {"modelId":"grok-future","name":"Future","_meta":{"reasoningEffort":"high","reasoningEfforts":[{"id":"high"},{"id":"unknown-effort"}]}},
        {"modelId":"--bad-flag","name":"Bad"}
    ]});
    let Some(DriveEvent::Models { models }) = GROK.models(&json!({"_meta":{"modelState":state}}))
    else {
        panic!("models")
    };
    assert_eq!(models.len(), 1);
    assert_eq!(models[0].efforts, ["high"]);
    assert_eq!(models[0].default_effort.as_deref(), Some("high"));
    assert!(models[0].default);
}

#[test]
fn th119_ambiguous_permission_identifiers_are_refused() {
    let frame = json!({"jsonrpc":"2.0","id":1,"method":"session/request_permission","params":{
        "toolCall":{"title":"tool"}, "options":[
            {"optionId":"same","kind":"allow_once"},{"optionId":"same","kind":"allow_always"}
        ]
    }});
    assert!(matches!(
        GROK.read(frame.to_string().as_bytes()).as_slice(),
        [DriveEvent::Unknown {
            stops_turn: true,
            ..
        }]
    ));
}

/// The record of a thread of an older runner holds these IDs, and Grok was measured with these
/// lines: a change here is a change of behaviour.
#[test]
fn th119_the_lines_of_grok_stay_as_they_were_measured() {
    let version = env!("CARGO_PKG_VERSION");
    assert_eq!(
        GROK.initialize(),
        json!({"jsonrpc":"2.0","id":"grok-initialize","method":"initialize","params":{
            "protocolVersion":1,"clientCapabilities":{},
            "clientInfo":{"name":"anima","version":version}
        }})
        .to_string()
    );
    assert_eq!(
        GROK.new_session("/work", Mode::FullAccess).as_deref(),
        Ok(
            json!({"jsonrpc":"2.0","id":"grok-session","method":"session/new","params":{
                "cwd":"/work","mcpServers":[],"_meta":{"yoloMode":true,"autoMode":false}
            }})
            .to_string()
            .as_str()
        )
    );
    let effort = GROK.setup_id(Setup::Effort);
    assert_eq!(
        GROK.configure(&effort, "s", Setting::Effort(Effort::High)),
        json!({"jsonrpc":"2.0","id":"grok-effort","method":"session/set_config_option","params":{
            "sessionId":"s","configId":"reasoning_effort","value":"high"
        }})
        .to_string()
    );
    assert_eq!(GROK.turn_id(3), "grok-turn-3");
    assert_eq!(GROK.change_id(4), "grok-change-4");
    let launched = Launch {
        program: Program::Grok,
        path: "/usr/bin/grok".into(),
        mode: Mode::Ask,
        model: None,
        effort: None,
        session: SessionStart::New(uuid::Uuid::nil()),
        mcp_config: None,
    }
    .invocation()
    .expect("Ask");
    assert_eq!(launched.args, ["agent", "--no-leader", "stdio"]);
}

#[test]
fn th119_a_mode_that_the_program_cannot_hold_never_reaches_a_session() {
    for mode in [Mode::AcceptEdits, Mode::Plan] {
        assert!(!Program::Grok.holds(mode));
        assert!(GROK.new_session("/work", mode).is_err());
    }
}

fn asked(tool: &serde_json::Value, options: &serde_json::Value) -> Vec<DriveEvent> {
    let frame = json!({"jsonrpc":"2.0","id":1,"method":"session/request_permission","params":{
        "toolCall":tool,"options":options
    }});
    GROK.read(frame.to_string().as_bytes())
}

#[test]
fn th119_a_request_says_what_it_does_when_the_program_leaves_the_input_out() {
    let once = json!([{"optionId":"once","kind":"allow_once"}]);
    let tool = json!({"kind":"delete","title":"Delete notes","locations":[{"path":"/work/notes"}],
        "content":[{"type":"diff","path":"/work/a","oldText":"old\u{202e}","newText":"new"}]});
    let events = asked(&tool, &once);
    let [DriveEvent::Request(request)] = events.as_slice() else {
        panic!("{events:?}")
    };
    assert_eq!(request.subject, "Delete notes\n/work/notes");
    assert_eq!(request.diff.as_deref(), Some("/work/a\n- old\n+ new"));
    for nothing in [
        json!({"kind":"delete"}),
        json!({"kind":"delete","title":" ","rawInput":{}}),
    ] {
        assert!(matches!(
            asked(&nothing, &once).as_slice(),
            [DriveEvent::Unknown {
                stops_turn: true,
                ..
            }]
        ));
    }
}

#[test]
fn th119_of_two_one_time_allows_none_is_chosen_for_the_person() {
    let options = json!([
        {"optionId":"all","kind":"allow_once","name":"Allow all edits"},
        {"optionId":"this","kind":"allow_once","name":"Allow this edit"},
        {"optionId":"no","kind":"reject_once"}
    ]);
    let events = asked(&json!({"title":"Edit"}), &options);
    let [DriveEvent::Request(request)] = events.as_slice() else {
        panic!("{events:?}")
    };
    assert!(GROK.answer(request, &Answer::Allow).is_err());
    let no = Answer::Deny {
        message: String::new(),
    };
    assert!(GROK.answer(request, &no).expect("deny").contains("\"no\""));
}
