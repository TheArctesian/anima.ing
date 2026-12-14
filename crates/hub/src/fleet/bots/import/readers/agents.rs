//! The agent files of Claude Code (`.claude/agents/*.md`), Grok (`.grok/agents/*.md`), GitHub
//! Copilot (`.github/agents/*.agent.md`) and `OpenCode` (`.opencode/agents/*.md`): Markdown with
//! frontmatter. The name, the description and the body come across; `tools`, `model`,
//! `mcpServers`, `hooks`, `permissionMode` and each other field stay behind.

use super::frontmatter::{self, Page};
use super::{Outcome, not_of_this_source, other_keys, with_description};
use crate::fleet::bots::import::model::{Found, Skip, SourceFile};
use crate::fleet::bots::import::names;
use crate::fleet::bots::model::Program;

/// The agents whose frontmatter names them; a file with no name is named for its file, less
/// `suffix`.
pub(super) fn read(files: &[SourceFile], suffix: &str) -> Vec<Outcome> {
    files
        .iter()
        .map(|file| agent(file, suffix, &["name", "description"]))
        .collect()
}

/// The agents of `OpenCode`, which are named for their file.
pub(super) fn read_unnamed(files: &[SourceFile]) -> Vec<Outcome> {
    files
        .iter()
        .map(|file| agent(file, ".md", &["description"]))
        .collect()
}

fn agent(file: &SourceFile, suffix: &str, allowed: &[&str]) -> Outcome {
    if !names::has_extension(&file.path, "md") {
        return not_of_this_source(file);
    }
    let Some(Page { fields, body }) = frontmatter::read(&file.text) else {
        return Err(Skip::new(&file.path, "the frontmatter is not valid YAML"));
    };
    let named = allowed
        .contains(&"name")
        .then(|| fields.get("name").and_then(|name| name.text()))
        .flatten();
    let name = named.unwrap_or_else(|| names::stem(&file.path, suffix));
    let description = fields.get("description").and_then(|line| line.text());
    let instructions = with_description(description, body);
    let mut found = Found::new(&file.path, name, Program::ClaudeCode, instructions);
    found.left_out = other_keys(fields.keys(), allowed);
    Ok(found)
}
