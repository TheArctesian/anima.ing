//! The operator's saved choice for each MCP tool (MCP-002, MCP-012); the commands do the file I/O.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::catalogue::{Kind, ToolSet, joined, names};
use super::tools::Entry;
use crate::contexts::config::McpPermissions;
use crate::failure::{Failure, Hint};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Allow,
    /// Each call needs the person's approval (MCP-013).
    Ask,
    /// Not listed, and refused if called.
    Off,
}

impl State {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Ask => "ask",
            Self::Off => "off",
        }
    }

    fn named(name: &str) -> Option<Self> {
        [Self::Allow, Self::Ask, Self::Off]
            .into_iter()
            .find(|state| state.name() == name)
    }

    /// The state of every tool with nothing saved (MCP-024, R-120).
    pub const BUILT_IN: Self = Self::Allow;
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Permissions {
    pub read: Option<State>,
    pub change: Option<State>,
    /// A destructive tool with no choice of its own asks at least (MCP-025).
    pub ask_destructive: bool,
    pub tools: BTreeMap<String, State>,
}

impl Permissions {
    /// # Errors
    /// [`Failure::Usage`] when the file names a state or a set that does not exist.
    pub fn from_saved(saved: &McpPermissions, catalogue: &[Entry]) -> Result<Self, Failure> {
        let mut permissions = Self {
            read: saved.read.as_deref().map(parse_state).transpose()?,
            change: saved.change.as_deref().map(parse_state).transpose()?,
            ask_destructive: saved.ask_destructive,
            tools: BTreeMap::new(),
        };
        let offered = parse_sets(&saved.toolsets)?;
        let write = parse_sets(&saved.write)?;
        // That form named each set whose change tools were on, so the others stay off.
        let limited = !(offered.is_empty() && write.is_empty());
        for entry in catalogue {
            if !offered.is_empty() && !offered.contains(&entry.set) {
                permissions.choose(entry.name, State::Off);
            } else if entry.kind() == Kind::Change && write.contains(&entry.set) {
                permissions.choose(entry.name, State::Allow);
            } else if entry.kind() == Kind::Change && limited {
                permissions.choose(entry.name, State::Off);
            }
        }
        for (name, state) in &saved.tools {
            permissions.choose(name, parse_state(state)?);
        }
        Ok(permissions)
    }

    #[must_use]
    pub fn to_saved(&self) -> McpPermissions {
        McpPermissions {
            read: self.read.map(|state| state.name().to_owned()),
            change: self.change.map(|state| state.name().to_owned()),
            ask_destructive: self.ask_destructive,
            tools: self
                .tools
                .iter()
                .map(|(name, state)| (name.clone(), state.name().to_owned()))
                .collect(),
            toolsets: Vec::new(),
            write: Vec::new(),
        }
    }

    #[must_use]
    pub fn choice(&self, name: &str, kind: Kind) -> Option<State> {
        self.tools.get(name).copied().or(match kind {
            Kind::Read => self.read,
            Kind::Change => self.change,
        })
    }

    /// The operator's choice for the tool itself wins; the switch only narrows a default.
    #[must_use]
    pub fn state(&self, tool: &Entry) -> State {
        if let Some(chosen) = self.tools.get(tool.name) {
            return *chosen;
        }
        let default = (self.choice(tool.name, tool.kind())).unwrap_or(State::BUILT_IN);
        if self.ask_destructive && tool.definition.destructive() {
            default.max(State::Ask)
        } else {
            default
        }
    }

    pub fn choose(&mut self, name: &str, state: State) {
        self.tools.insert(name.to_owned(), state);
    }

    /// Without a set the kind defaults change, so tools added later follow them. Allowing every
    /// change tool turns the switch of MCP-025 off, or the destructive ones would still ask.
    pub fn choose_all(&mut self, state: State, scope: Scope, catalogue: &[Entry]) {
        let kinds: Vec<Kind> = scope
            .kind
            .map_or(vec![Kind::Read, Kind::Change], |kind| vec![kind]);
        let in_scope = catalogue
            .iter()
            .filter(|entry| kinds.contains(&entry.kind()))
            .filter(|entry| scope.set.is_none_or(|set| entry.set == set));
        if scope.set.is_some() {
            for entry in in_scope {
                self.choose(entry.name, state);
            }
            return;
        }
        for entry in in_scope {
            self.tools.remove(entry.name);
        }
        for kind in kinds {
            match kind {
                Kind::Read => self.read = Some(state),
                Kind::Change => {
                    self.change = Some(state);
                    self.ask_destructive &= state != State::Allow;
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scope {
    pub set: Option<ToolSet>,
    pub kind: Option<Kind>,
}

/// # Errors
/// [`Failure::Usage`] (exit 2) naming the unknown name and listing the valid ones.
pub fn resolve(asked: &[String], catalogue: &[Entry]) -> Result<Vec<&'static str>, Failure> {
    let mut tools = Vec::new();
    for name in asked {
        let name = name.trim();
        if let Some(set) = ToolSet::named(name) {
            tools.extend(catalogue.iter().filter(|e| e.set == set).map(|e| e.name));
        } else if let Some(entry) = catalogue.iter().find(|entry| entry.name == name) {
            tools.push(entry.name);
        } else {
            let tools: Vec<&str> = catalogue.iter().map(|entry| entry.name).collect();
            return Err(Failure::Usage {
                message: format!(
                    "There is no MCP tool or tool set named {}. Tool sets: {}. Tools: {}.",
                    crate::mcp::untrusted::capped(name, 100),
                    names(&ToolSet::ALL),
                    joined(&tools)
                ),
                hint: Some(Hint::run("anima mcp permissions show")),
            });
        }
    }
    Ok(tools)
}

fn parse_state(name: &str) -> Result<State, Failure> {
    State::named(name).ok_or_else(|| saved_error(&format!("the state {name}"), "allow, ask, off"))
}

fn parse_sets(sets: &[String]) -> Result<Vec<ToolSet>, Failure> {
    sets.iter()
        .map(|name| {
            ToolSet::named(name)
                .ok_or_else(|| saved_error(&format!("the tool set {name}"), &names(&ToolSet::ALL)))
        })
        .collect()
}

fn saved_error(what: &str, valid: &str) -> Failure {
    Failure::Usage {
        message: format!(
            "The saved MCP permissions name {}, which does not exist. Valid: {valid}.",
            crate::mcp::untrusted::capped(what, 100)
        ),
        hint: Some(Hint::run("anima mcp permissions reset")),
    }
}

#[cfg(test)]
mod tests;
