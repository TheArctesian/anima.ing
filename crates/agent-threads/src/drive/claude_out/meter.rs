//! Attestation of the published Claude Code usage receipt.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::ClaudeDecoder;

/// Which fresh local session may publish cumulative Claude usage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaudeUsageScope {
    #[default]
    Disabled,
    Fresh(Uuid),
    Attested(Uuid),
}

impl ClaudeUsageScope {
    #[must_use]
    pub const fn disabled(&self) -> bool {
        matches!(self, Self::Disabled)
    }
}

impl ClaudeDecoder {
    #[must_use]
    pub const fn usage_scope(&self) -> ClaudeUsageScope {
        self.usage_scope
    }

    pub fn set_usage_scope(&mut self, scope: ClaudeUsageScope) {
        self.usage_scope = scope;
    }

    pub(super) fn attest_usage(&mut self, value: &Value, id: &str) {
        if let ClaudeUsageScope::Fresh(expected) | ClaudeUsageScope::Attested(expected) =
            self.usage_scope
        {
            self.usage_scope = if Uuid::parse_str(id).ok() == Some(expected)
                && value["claude_code_version"] == "2.1.332"
            {
                ClaudeUsageScope::Attested(expected)
            } else {
                ClaudeUsageScope::Fresh(expected)
            };
        }
    }
}
