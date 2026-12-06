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
    ProviderUnavailable,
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

#[derive(Clone, Copy)]
enum FixtureOutput<'a> {
    Exchange(&'a str),
    ProviderUnavailable,
}

fn evaluate<'a>(
    fixture: &'a str,
    program: Program,
    model: &'a str,
    output: FixtureOutput<'_>,
) -> Report<'a> {
    let events = match output {
        FixtureOutput::Exchange(lines) => match program {
            Program::Codex => codex(lines),
            Program::ClaudeCode => claude(lines),
            Program::Grok => panic!("no Grok fixture for this rubric"),
        },
        FixtureOutput::ProviderUnavailable => Vec::new(),
    };
    let observed = events
        .iter()
        .filter_map(|event| match event {
            DriveEvent::Message { text, parent: None } => Some(text.clone()),
            _ => None,
        })
        .collect::<Vec<_>>();
    let result = if matches!(output, FixtureOutput::ProviderUnavailable) {
        ResultKind::ProviderUnavailable
    } else if ends(&events) != [TurnOutcome::Completed] {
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
fn code_output_evaluations_record_results_separately_from_provider_availability() {
    let codex_pass = r#"{"method":"item/agentMessage/delta","params":{"delta":"RESULT: "}}
{"method":"item/agentMessage/delta","params":{"delta":"8"}}
{"method":"item/completed","params":{"item":{"type":"agentMessage","id":"fixture-answer","text":"RESULT: 8"}}}
{"method":"turn/completed","params":{"turn":{"id":"fixture-turn","status":"completed"}}}"#;
    let claude_pass = r#"{"type":"assistant","parent_tool_use_id":null,"message":{"content":[{"type":"text","text":"RESULT: 8"}]}}
{"type":"result","subtype":"success","is_error":false,"stop_reason":"end_turn"}"#;
    let streamed_only = r#"{"method":"item/agentMessage/delta","params":{"delta":"RESULT: 8"}}"#;
    let wrong_final = codex_pass.replace("\"text\":\"RESULT: 8\"", "\"text\":\"RESULT: 9\"");

    for (fixture, program, model, output, expected) in [
        (
            "codex-final",
            Program::Codex,
            "synthetic-codex",
            FixtureOutput::Exchange(codex_pass),
            ResultKind::Pass,
        ),
        (
            "claude-final",
            Program::ClaudeCode,
            "synthetic-claude",
            FixtureOutput::Exchange(claude_pass),
            ResultKind::Pass,
        ),
        (
            "wrong-final",
            Program::Codex,
            "synthetic-codex",
            FixtureOutput::Exchange(&wrong_final),
            ResultKind::RubricMismatch,
        ),
        (
            "interrupted",
            Program::Codex,
            "synthetic-codex",
            FixtureOutput::Exchange(streamed_only),
            ResultKind::Incomplete,
        ),
        (
            "provider-unavailable",
            Program::ClaudeCode,
            "synthetic-claude",
            FixtureOutput::ProviderUnavailable,
            ResultKind::ProviderUnavailable,
        ),
    ] {
        let report = evaluate(fixture, program, model, output);
        assert_eq!(report.result, expected, "{report:?}");
        println!(
            "{}",
            serde_json::to_string(&report).expect("serialize synthetic evaluation")
        );
    }
}
