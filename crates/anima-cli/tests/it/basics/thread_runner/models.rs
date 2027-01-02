use std::time::Duration;

use agent_threads::control::{Action, ListState, ModelRow, Outcome, ProgramState};
use agent_threads::drive::{ModelChoice, Program};
use tokio::io::{AsyncBufReadExt as _, BufReader};
use tokio::net::UnixListener;

use super::{local_runner, runner_call, runner_reply};
use crate::kit;

const RAW: &str = "Raw runner detail must stay out of the terminal.";
const GENERIC: &str =
    "No agent program of this computer gave its models: none was found, or none answered.\n";

fn provider(program: Program, state: ListState) -> ProgramState {
    ProgramState {
        signed_out: false,
        program,
        state,
        since: None,
        reason: Some(RAW.to_owned()),
        can: None,
    }
}

#[tokio::test]
async fn th104_models_explains_each_missing_catalogue_but_keeps_json_model_rows() {
    let models = vec![ModelRow {
        program: Program::Codex,
        models: vec![ModelChoice {
            value: "fixture-model".into(),
            name: "Fixture model".into(),
            ..ModelChoice::default()
        }],
        at: chrono::DateTime::default(),
    }];
    let outcome = Outcome::Models {
        models: models.clone(),
        programs: vec![
            provider(Program::ClaudeCode, ListState::Failed),
            provider(Program::Codex, ListState::Listed),
            provider(Program::Grok, ListState::Missing),
        ],
    };
    let human = run_models(&["code", "models", "--no-input"], outcome.clone()).await;
    assert!(human.stdout.contains("Fixture model"));
    assert_eq!(
        human.stderr,
        "Claude Code: Model discovery failed. Retry after one minute.\nGrok: Program executable not found.\n"
    );
    human.assert_never_shows(RAW);

    let machine = run_models(&["code", "models", "--no-input", "--json"], outcome).await;
    assert_eq!(
        machine.json(),
        serde_json::to_value(models).expect("model rows")
    );
    assert_eq!(machine.stderr, "");
}

#[tokio::test]
async fn th104_models_reports_pending_states_when_no_provider_has_a_catalogue() {
    let outcome = Outcome::Models {
        models: vec![],
        programs: vec![
            provider(Program::ClaudeCode, ListState::Asking),
            provider(Program::Codex, ListState::Listed),
            provider(Program::Grok, ListState::NotAsked),
        ],
    };
    let human = run_models(&["code", "models", "--no-input"], outcome.clone()).await;
    assert_eq!(human.stdout, "");
    assert_eq!(
        human.stderr,
        "Claude Code: Model discovery is still running.\nCodex: The runner returned no models.\nGrok: The runner has not requested models yet.\n"
    );

    let machine = run_models(&["code", "models", "--no-input", "--json"], outcome).await;
    assert_eq!(machine.stdout, "");
    assert_eq!(machine.stderr, GENERIC);
}

#[tokio::test]
async fn th104_models_keeps_the_legacy_fallback_without_provider_statuses() {
    let outcome = Outcome::Models {
        models: vec![],
        programs: vec![],
    };
    for flags in [
        &["code", "models", "--no-input"][..],
        &["code", "models", "--no-input", "--json"],
    ] {
        let output = run_models(flags, outcome.clone()).await;
        assert_eq!(output.stdout, "");
        assert_eq!(output.stderr, GENERIC);
    }
}

#[tokio::test]
async fn thr_214_models_says_what_each_program_can_do_and_never_calls_it_proved() {
    let outcome = Outcome::Models {
        models: vec![],
        programs: vec![ProgramState {
            signed_out: false,
            can: Some(Program::Grok.capabilities()),
            ..provider(Program::Grok, ListState::Missing)
        }],
    };
    let human = run_models(&["code", "models", "--no-input"], outcome).await;
    assert_eq!(
        human.stderr,
        "Grok: Program executable not found.\nGrok: modes Ask, Full access; approvals (not measured), plan steps (not measured), images (not measured), models (seen at 1.0.92).\n"
    );
}

async fn run_models(args: &[&str], answer: Outcome) -> kit::Outcome {
    let (_root, listener, anima) = local_runner();
    let (output, ()) = tokio::time::timeout(Duration::from_secs(10), async {
        tokio::join!(anima.run(args), serve_models(listener, answer))
    })
    .await
    .expect("CLI gets the provider list and exits");
    assert_eq!(output.code, 0, "{output:?}");
    output
}

async fn serve_models(listener: UnixListener, answer: Outcome) {
    let (stream, _) = listener.accept().await.expect("CLI connects");
    let (read, mut write) = stream.into_split();
    let request = BufReader::new(read)
        .lines()
        .next_line()
        .await
        .expect("read")
        .expect("models call");
    let request = runner_call(&request);
    assert!(matches!(request.action, Action::Models));
    runner_reply(&mut write, request.id, answer).await;
}
