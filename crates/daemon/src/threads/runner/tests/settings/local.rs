//! A local switch changes the window only once its holder accepts the route.
use super::{Change, DriveEvent, Refusal, Step, Thread, codex_in_a_turn, counter, idle_claude};
use agent_threads::control::ProviderAddress;

fn local(thread: &mut Thread) {
    thread.row.provider_address = Some(ProviderAddress::Local {
        origin: "http://127.0.0.1:1".into(),
        model: "@ollama/original".into(),
    });
}

const CLAUDE_USAGE: &str = r#"{"type":"result","subtype":"success","is_error":false,"result":"ok","terminal_reason":"completed","usage":{"iterations":[{"input_tokens":799,"output_tokens":1}]},"modelUsage":{"local":{"contextWindow":10000}}}"#;

#[test]
fn local_agent_claude_switch_guard_keeps_history_and_window_until_accepted() {
    let mut thread = idle_claude();
    local(&mut thread);
    thread.line(CLAUDE_USAGE, &mut counter());
    let prior = thread.row.clone();
    let refusal = thread.prepare_window(Some(1000)).unwrap_err();
    assert!(matches!(refusal, Refusal::CannotChange { said } if said.contains("/compact")));
    assert_eq!(thread.row, prior);
    assert!(thread.can_select_local());
    thread.prepare_window(Some(1001)).unwrap();
    assert!(!thread.can_select_local());
    thread.finish_window(false);
    assert_eq!(thread.row, prior);
    thread.prepare_window(Some(2000)).unwrap();
    thread.finish_window(true);
    let mut thread = Thread::restore(thread.saved(), None);
    thread.line(CLAUDE_USAGE, &mut counter());
    let usage = thread.row.usage.as_ref().unwrap();
    assert_eq!(usage.window, Some(2000));
    assert_eq!(usage.context, Some(800));
    thread.prepare_window(None).unwrap();
    thread.finish_window(true);
    thread.line(CLAUDE_USAGE, &mut counter());
    assert_eq!(thread.row.usage.unwrap().window, None);
}

#[test]
fn local_agent_codex_usage_warns_once_when_selected_window_fills() {
    let mut ids = counter();
    let (mut thread, _) = codex_in_a_turn(&mut ids);
    local(&mut thread);
    assert!(!thread.can_select_local());
    thread.line(
        r#"{"method":"turn/completed","params":{"turn":{"id":"u1","status":"completed"}}}"#,
        &mut ids,
    );
    assert!(thread.can_select_local());
    thread.prepare_window(Some(1000)).unwrap();
    thread.finish_window(true);
    let usage = r#"{"method":"thread/tokenUsage/updated","params":{"threadId":"th","tokenUsage":{"last":{"totalTokens":850},"modelContextWindow":99999}}}"#;
    for expected in [true, false] {
        let steps = thread.line(usage, &mut ids);
        let mut events = steps.iter().filter_map(|step| match step {
            Step::Change(Change::Said { event }) => Some(event),
            _ => None,
        });
        assert!(events.clone().any(|event| matches!(event,
            DriveEvent::Usage { usage } if usage.window == Some(1000)
        )));
        let warned = events.any(|event| {
            matches!(event,
                DriveEvent::Notice { text } if text.contains("Compact")
            )
        });
        assert_eq!(warned, expected);
        assert!(steps.iter().all(|s| !matches!(s, Step::Write(_))));
    }
    assert_eq!(thread.row.usage.unwrap().window, Some(1000));
}
