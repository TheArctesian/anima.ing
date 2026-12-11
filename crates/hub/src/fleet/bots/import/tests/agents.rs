//! The agent files of Claude Code, Grok, GitHub Copilot, `OpenCode` and Codex (THR-292).

use super::{SECRET, file, read};
use crate::fleet::bots::import::Source;
use crate::fleet::bots::model::Program;

/// An agent whose frontmatter holds a secret in `env`, `headers`, `mcpServers` and `hooks`.
fn markdown(name_line: &str) -> String {
    format!(
        "---\n{name_line}description: Reviews pull requests\ntools: Read, Grep\nmodel: opus\n\
         permissionMode: acceptEdits\nmcpServers:\n  github:\n    command: npx\n    env:\n      \
         GITHUB_TOKEN: {SECRET}\n    headers:\n      Authorization: Bearer {SECRET}\nhooks:\n  \
         PreToolUse: echo {SECRET}\nenv:\n  API_KEY: {SECRET}\nanthropic_api_key: \"${{{{ \
         secrets.ANTHROPIC_API_KEY }}}}\"\n---\nYou review the pull request.\n"
    )
}

#[test]
fn thr_292_a_claude_code_agent_brings_its_name_description_and_body_only() {
    let text = markdown("name: Code Reviewer\n");
    let preview = read(
        Source::ClaudeCodeAgent,
        &[file(".claude/agents/review.md", &text)],
    );
    assert!(preview.skipped.is_empty(), "{:?}", preview.skipped);
    let draft = &preview.drafts[0];
    assert_eq!(draft.origin, ".claude/agents/review.md");
    assert_eq!(draft.name, "code-reviewer");
    assert_eq!(draft.program, Program::ClaudeCode);
    assert_eq!(
        draft.instructions,
        "Reviews pull requests\n\nYou review the pull request."
    );
    assert_eq!(draft.schedule, None);
    assert_eq!(draft.events.len(), 0);
    assert_eq!(
        draft.left_out,
        [
            "tools",
            "model",
            "permissionMode",
            "mcpServers",
            "hooks",
            "env",
            "anthropic_api_key"
        ]
    );
}

#[test]
fn thr_292_grok_copilot_and_opencode_agents_share_the_reader() {
    for (source, path, name_line, name) in [
        (
            Source::GrokAgent,
            ".grok/agents/r.md",
            "name: Grok Reviewer\n",
            "grok-reviewer",
        ),
        (
            Source::CopilotAgent,
            ".github/agents/triage.agent.md",
            "",
            "triage",
        ),
        (
            Source::OpencodeAgent,
            ".opencode/agents/fixer.md",
            "name: Ignored\n",
            "fixer",
        ),
    ] {
        let preview = read(source, &[file(path, &markdown(name_line))]);
        let draft = &preview.drafts[0];
        assert_eq!(draft.name, name, "{source:?}");
        assert_eq!(draft.program, Program::ClaudeCode);
        assert!(draft.left_out.contains(&"mcpServers".to_owned()));
        assert!(draft.left_out.contains(&"env".to_owned()));
    }
    let opencode = read(
        Source::OpencodeAgent,
        &[file("fixer.md", &markdown("name: Ignored\n"))],
    );
    assert!(opencode.drafts[0].left_out.contains(&"name".to_owned()));
}

#[test]
fn thr_292_a_codex_agent_brings_its_developer_instructions_for_codex() {
    let text = format!(
        "name = \"Nightly Fixer\"\ndescription = \"Fixes the build\"\n\
         developer_instructions = \"\"\"\nRun the tests and fix them.\n\"\"\"\nmodel = \"gpt-5\"\n\
         model_reasoning_effort = \"high\"\n[mcp_servers.github]\ncommand = \"npx\"\n\
         env = {{ GITHUB_TOKEN = \"{SECRET}\" }}\n[mcp_servers.web]\nurl = \"https://x.invalid\"\n\
         http_headers = {{ Authorization = \"Bearer {SECRET}\" }}\n"
    );
    let preview = read(
        Source::CodexAgent,
        &[file(".codex/agents/fixer.toml", &text)],
    );
    let draft = &preview.drafts[0];
    assert_eq!(draft.name, "nightly-fixer");
    assert_eq!(draft.program, Program::Codex);
    assert_eq!(
        draft.instructions,
        "Fixes the build\n\nRun the tests and fix them."
    );
    assert_eq!(
        draft.left_out,
        ["mcp_servers", "model", "model_reasoning_effort"]
    );
}

#[test]
fn thr_292_a_file_of_another_kind_or_broken_text_is_skipped_with_a_reason() {
    let preview = read(
        Source::ClaudeCodeAgent,
        &[
            file("notes.txt", SECRET),
            file("bad.md", &format!("---\nname: [{SECRET}\n---\nbody")),
        ],
    );
    assert_eq!(preview.drafts.len(), 0);
    let reasons: Vec<&str> = preview.skipped.iter().map(|s| s.reason.as_str()).collect();
    assert_eq!(
        reasons,
        [
            "not a file of this source",
            "the frontmatter is not valid YAML"
        ]
    );
    let toml = read(
        Source::CodexAgent,
        &[file("x.toml", &format!("key = {SECRET}"))],
    );
    assert_eq!(toml.skipped[0].reason, "the file is not valid TOML");
}
