//! A workflow of GitHub that runs claude-code-action or codex-action (THR-292).

use super::{SECRET, at, every, file, read};
use crate::fleet::bots::import::Source;
use crate::fleet::bots::model::{EventKind, Program, Weekday};

const WEEKDAYS: [Weekday; 5] = [
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
];

fn claude() -> String {
    format!(
        r#"name: Claude Review
on:
  issue_comment:
    types: [created]
  issues:
    types: [opened, labeled]
  pull_request:
    types: [opened]
  schedule:
    - cron: "30 9 * * 1-5"
    - cron: "0 9 1 * *"
  workflow_dispatch:
permissions:
  contents: write
env:
  DEPLOY_KEY: {SECRET}
jobs:
  claude:
    runs-on: ubuntu-latest
    env:
      TOKEN: {SECRET}
    steps:
      - uses: actions/checkout@v4
      - uses: anthropics/claude-code-action@v1
        env:
          ANTHROPIC_BASE_URL: https://{SECRET}.invalid
        with:
          anthropic_api_key: ${{{{ secrets.ANTHROPIC_API_KEY }}}}
          github_token: ${{{{ secrets.GH_PAT }}}}
          claude_args: --model opus --mcp-config '{{"mcpServers":{{"x":{{"headers":{{"a":"{SECRET}"}}}}}}}}'
          settings: '{{"env":{{"K":"{SECRET}"}}}}'
          prompt: |
            Review the pull request. Use ${{{{ secrets.REVIEW_TOKEN }}}} to post.
            The comment was ${{{{ github.event.comment.body }}}}.
"#
    )
}

#[test]
fn thr_292_a_claude_workflow_brings_its_prompt_triggers_and_schedule() {
    let preview = read(
        Source::GithubWorkflow,
        &[file(".github/workflows/claude.yml", &claude())],
    );
    assert!(preview.skipped.is_empty(), "{:?}", preview.skipped);
    let draft = &preview.drafts[0];
    assert_eq!(draft.name, "claude-review");
    assert_eq!(draft.program, Program::ClaudeCode);
    assert_eq!(
        draft.instructions,
        "Review the pull request. Use  to post.\nThe comment was ${{ github.event.comment.body }}."
    );
    assert_eq!(
        draft.events,
        [
            EventKind::Mention,
            EventKind::Label,
            EventKind::IssueOpened,
            EventKind::PullRequestOpened
        ]
    );
    assert_eq!(draft.schedule, at("09:30", &WEEKDAYS, "UTC"));
    for name in [
        "secrets.REVIEW_TOKEN",
        "secrets.ANTHROPIC_API_KEY",
        "secrets.GH_PAT",
        "anthropic_api_key",
        "github_token",
        "claude_args",
        "settings",
        "permissions",
        "env",
        "on.workflow_dispatch",
        "schedule 0 9 1 * *",
    ] {
        assert!(
            draft.left_out.contains(&name.to_owned()),
            "{name}: {:?}",
            draft.left_out
        );
    }
}

#[test]
fn thr_294_an_opened_issue_or_pull_request_comes_across_and_other_types_stay_behind() {
    let text = "on:\n  issues:\n    types: [opened, closed]\n  pull_request_target:\n    \
                types: [opened]\n  pull_request:\n    types: [synchronize]\njobs:\n  c:\n    \
                steps:\n      - uses: anthropics/claude-code-action@v1\n        with:\n          \
                prompt: Look at it.\n";
    let preview = read(Source::GithubWorkflow, &[file("look.yml", text)]);
    let draft = &preview.drafts[0];
    assert_eq!(
        draft.events,
        [EventKind::IssueOpened, EventKind::PullRequestOpened]
    );
    assert!(draft.left_out.contains(&"on.issues".to_owned()));
    assert!(draft.left_out.contains(&"on.pull_request".to_owned()));
    assert!(
        !draft
            .left_out
            .contains(&"on.pull_request_target".to_owned())
    );
}

#[test]
fn thr_292_a_codex_workflow_maps_a_failed_run_and_an_hourly_cron() {
    let text = format!(
        "on:\n  workflow_run:\n    workflows: [CI]\n    types: [completed]\n  schedule:\n    \
         - cron: '15 */6 * * *'\njobs:\n  fix:\n    steps:\n      - uses: openai/codex-action@main\n\
         \x20       with:\n          openai-api-key: ${{{{ secrets.OPENAI_API_KEY }}}}\n          \
         prompt: Fix the failed run.\n          sandbox: workspace-write\n          \
         codex-args: --config {SECRET}\n"
    );
    let preview = read(Source::GithubWorkflow, &[file("fix.yaml", &text)]);
    let draft = &preview.drafts[0];
    assert_eq!(draft.name, "fix");
    assert_eq!(draft.program, Program::Codex);
    assert_eq!(draft.instructions, "Fix the failed run.");
    assert_eq!(draft.events, [EventKind::FailedWorkflowRun]);
    assert_eq!(draft.schedule, every(6, "UTC"));
    assert_eq!(
        draft.left_out,
        [
            "openai-api-key",
            "sandbox",
            "codex-args",
            "secrets.OPENAI_API_KEY"
        ]
    );
}

#[test]
fn thr_292_a_workflow_with_no_agent_or_no_prompt_gives_no_draft() {
    let plain = format!(
        "on: push\njobs:\n  build:\n    env:\n      K: {SECRET}\n    steps:\n      - run: make\n"
    );
    let bare = "on: issue_comment\njobs:\n  c:\n    steps:\n      - uses: anthropics/claude-code-action@v1\n        with:\n          anthropic_api_key: ${{ secrets.A }}\n";
    let preview = read(
        Source::GithubWorkflow,
        &[
            file("ci.yml", &plain),
            file("claude.yml", bare),
            file("README.md", "x"),
        ],
    );
    assert_eq!(preview.drafts.len(), 0);
    let reasons: Vec<&str> = preview.skipped.iter().map(|s| s.reason.as_str()).collect();
    assert_eq!(
        reasons,
        [
            "the workflow runs neither claude-code-action nor codex-action",
            "the workflow gives no prompt",
            "not a file of this source",
        ]
    );
}
