//! The agent files of Codex (`.codex/agents/*.toml`): `name`, `description` and
//! `developer_instructions` come across; `model`, `model_reasoning_effort`, `sandbox_mode`,
//! `mcp_servers` and each other key stay behind. The TOML parser has its own depth limit.

use toml::{Table, Value};

use super::{Outcome, not_of_this_source, other_keys, with_description};
use crate::fleet::bots::import::model::{Found, Skip, SourceFile};
use crate::fleet::bots::import::names;
use crate::fleet::bots::model::Program;

const ALLOWED: [&str; 3] = ["name", "description", "developer_instructions"];

pub(super) fn read(files: &[SourceFile]) -> Vec<Outcome> {
    files.iter().map(agent).collect()
}

fn text<'a>(table: &'a Table, key: &str) -> Option<&'a str> {
    table.get(key).and_then(Value::as_str)
}

fn agent(file: &SourceFile) -> Outcome {
    if !names::has_extension(&file.path, "toml") {
        return not_of_this_source(file);
    }
    let Ok(table) = file.text.parse::<Table>() else {
        return Err(Skip::new(&file.path, "the file is not valid TOML"));
    };
    let name = text(&table, "name").unwrap_or_else(|| names::stem(&file.path, ".toml"));
    let prompt = text(&table, "developer_instructions").unwrap_or_default();
    let instructions = with_description(text(&table, "description"), prompt);
    let mut found = Found::new(&file.path, name, Program::Codex, instructions);
    found.left_out = other_keys(table.keys().map(|key| Some(key.as_str())), &ALLOWED);
    Ok(found)
}
