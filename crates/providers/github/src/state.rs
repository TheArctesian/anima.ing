//! The provider's slice of the sync state (SRC-004).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

const VERSION: u8 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Phase {
    List,
    Signs,
    /// The social previews of the listed repositories (PRO-074).
    Previews,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Step {
    Tree,
    Deployments,
    History,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Pending {
    pub id: String,
    pub name: String,
    pub branch: String,
    pub pushed_at: Option<String>,
    pub step: Step,
}

/// A listed repository and its GraphQL node id, to ask for its social preview.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Node {
    pub id: String,
    pub graphql_id: String,
    pub name: String,
}

/// A custom social preview to fetch. Its address is in [`Slice::volatile`], never here: it can
/// hold a token of a private repository (K-E1 Section 1a).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Fetch {
    pub id: String,
    #[serde(default)]
    pub graphql_id: String,
    pub name: String,
}

/// `seen` maps a repository id to the `pushed_at` its signs were last read at. `copies` maps a
/// repository id to the address of its stored preview without the query, which holds no token.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Slice {
    pub v: u8,
    pub phase: Phase,
    pub page: u32,
    pub listed: Vec<String>,
    pub pending: Vec<Pending>,
    pub seen: BTreeMap<String, Option<String>>,
    #[serde(default)]
    pub branches: BTreeMap<String, String>,
    /// The listed repositories, then the ones whose preview is still to be asked for.
    #[serde(default)]
    pub nodes: Vec<Node>,
    #[serde(default)]
    pub fetches: Vec<Fetch>,
    #[serde(default)]
    pub copies: BTreeMap<String, String>,
    /// The address of each queued fetch, by repository id. The hub never stores this key
    /// ([`source_exchange::VOLATILE`]), so a run that stops before the fetch leaves no address.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub volatile: BTreeMap<String, String>,
}

impl Slice {
    pub fn fresh() -> Self {
        Self {
            v: VERSION,
            phase: Phase::List,
            page: 1,
            listed: Vec::new(),
            pending: Vec::new(),
            seen: BTreeMap::new(),
            branches: BTreeMap::new(),
            nodes: Vec::new(),
            fetches: Vec::new(),
            copies: BTreeMap::new(),
            volatile: BTreeMap::new(),
        }
    }

    pub fn read(state: &Value) -> Self {
        serde_json::from_value::<Self>(state.clone())
            .ok()
            .filter(|slice| slice.v == VERSION)
            .unwrap_or_else(Self::fresh)
    }

    pub fn to_value(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }

    /// A fetch whose address did not survive the end of a run goes back to the query, which gives
    /// the address again.
    pub fn requeue_unaddressed(&mut self) {
        let (addressed, lost): (Vec<Fetch>, Vec<Fetch>) = std::mem::take(&mut self.fetches)
            .into_iter()
            .partition(|fetch| self.volatile.contains_key(&fetch.id));
        self.fetches = addressed;
        self.volatile
            .retain(|id, _| self.fetches.iter().any(|fetch| &fetch.id == id));
        let back = lost.into_iter().filter(|fetch| {
            !fetch.graphql_id.is_empty() && !self.nodes.iter().any(|node| node.id == fetch.id)
        });
        let back: Vec<Node> = back
            .map(|fetch| Node {
                id: fetch.id,
                graphql_id: fetch.graphql_id,
                name: fetch.name,
            })
            .collect();
        self.nodes.splice(0..0, back);
    }

    pub fn settle(&mut self) {
        if self.phase == Phase::Signs && self.pending.is_empty() {
            self.phase = Phase::Previews;
        }
        if self.phase == Phase::Previews && self.nodes.is_empty() && self.fetches.is_empty() {
            self.phase = Phase::Done;
        }
    }
}
