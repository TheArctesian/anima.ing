//! The tool calls of a program that names a tool first and gives its input later. The thread shows
//! each call one time, with its input.

use std::collections::BTreeMap;

use agent_threads::drive::DriveEvent;
use serde::{Deserialize, Serialize};

/// The most calls that are kept: a program that never ends its calls cannot fill the memory.
const MOST: usize = 1000;

/// The open calls by their ID: the name of the tool until the thread shows the call, then nothing.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Late(BTreeMap<String, Option<String>>);

impl Late {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// What the thread shows for `events`.
    pub fn shown(&mut self, events: Vec<DriveEvent>) -> Vec<DriveEvent> {
        events
            .into_iter()
            .flat_map(|event| self.one(event))
            .collect()
    }

    /// What the thread shows for `event`, a call or the end of one.
    fn one(&mut self, event: DriveEvent) -> Vec<DriveEvent> {
        match event {
            DriveEvent::ToolCall {
                id,
                name,
                input,
                parent,
            } => match self.0.get_mut(&id) {
                None => {
                    if self.0.len() < MOST {
                        self.0.insert(id, Some(name));
                        return Vec::new();
                    }
                    vec![DriveEvent::ToolCall {
                        id,
                        name,
                        input,
                        parent,
                    }]
                }
                Some(named) => named
                    .take()
                    .map(|name| DriveEvent::ToolCall {
                        id,
                        name,
                        input,
                        parent,
                    })
                    .into_iter()
                    .collect(),
            },
            DriveEvent::ToolOutput { ref id, .. } => {
                let call = self
                    .0
                    .remove(id)
                    .flatten()
                    .map(|name| DriveEvent::ToolCall {
                        id: id.clone(),
                        name,
                        input: "{}".to_owned(),
                        parent: None,
                    });
                call.into_iter().chain([event]).collect()
            }
            event => vec![event],
        }
    }
}
