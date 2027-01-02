//! TH154: reproducible output evaluations against the production provider decoders.

use serde::Serialize;

use super::{DriveEvent, Program, TurnOutcome, claude, codex, ends};

const RUBRIC: &str = "exact-result-v1";
const PROMPT: &str = "What is 3 + 5? Reply with exactly RESULT: 8 and no other text.";
const EXPECTED: &str = "RESULT: 8";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum ResultKind {
    Pass,
    RubricMismatch,
    Incomplete,
}

#[derive(Debug, Serialize)]
struct Report<'a> {
    fixture: &'a str,
    program: Program,
    model: &'a str,
    rubric: &'static str,
    prompt: &'static str,
    expected: &'static str,
    observed: Vec<String>,
    result: ResultKind,
}

fn evaluate<'a>(fixture: &'a str, program: Program, model: &'a str, lines: &str) -> Report<'a> {
    let events = match program {
        Program::Codex => codex(lines),
        Program::ClaudeCode => claude(lines),
        Program::Grok | Program::Copilot | Program::Opencode => {
            panic!("no fixture of this program for this rubric")
        }
    };
    let observed = events
        .iter()
        .filter_map(|event| match event {
            DriveEvent::Message { text, parent: None } => Some(text.clone()),
            _ => None,
        })
        .collect::<Vec<_>>();
    let result = if ends(&events) != [TurnOutcome::Completed] {
        ResultKind::Incomplete
    } else if observed == [EXPECTED] {
        ResultKind::Pass
    } else {
        ResultKind::RubricMismatch
    };
    Report {
        fixture,
        program,
        model,
        rubric: RUBRIC,
        prompt: PROMPT,
        expected: EXPECTED,
        observed,
        result,
    }
}

#[test]
fn code_output_evaluations_grade_the_final_message() {
    let codex_pass = r#"{"method":"item/agentMessage/delta","params":{"delta":"RESULT: "}}
{"method":"item/agentMessage/delta","params":{"delta":"8"}}
{"method":"item/completed","params":{"item":{"type":"agentMessage","id":"fixture-answer","text":"RESULT: 8"}}}
{"method":"turn/completed","params":{"turn":{"id":"fixture-turn","status":"completed"}}}"#;
    let claude_pass = r#"{"type":"assistant","parent_tool_use_id":null,"message":{"content":[{"type":"text","text":"RESULT: 8"}]}}
{"type":"result","subtype":"success","is_error":false,"stop_reason":"end_turn"}"#;
    let streamed_only = r#"{"method":"item/agentMessage/delta","params":{"delta":"RESULT: 8"}}"#;
    let wrong_final = codex_pass.replace("\"text\":\"RESULT: 8\"", "\"text\":\"RESULT: 9\"");

    for (fixture, program, model, lines, expected) in [
        (
            "codex-final",
            Program::Codex,
            "synthetic-codex",
            codex_pass,
            ResultKind::Pass,
        ),
        (
            "claude-final",
            Program::ClaudeCode,
            "synthetic-claude",
            claude_pass,
            ResultKind::Pass,
        ),
        (
            "wrong-final",
            Program::Codex,
            "synthetic-codex",
            &wrong_final,
            ResultKind::RubricMismatch,
        ),
        (
            "interrupted",
            Program::Codex,
            "synthetic-codex",
            streamed_only,
            ResultKind::Incomplete,
        ),
    ] {
        let report = evaluate(fixture, program, model, lines);
        assert_eq!(report.result, expected, "{report:?}");
        println!(
            "{}",
            serde_json::to_string(&report).expect("serialize synthetic evaluation")
        );
    }
}
