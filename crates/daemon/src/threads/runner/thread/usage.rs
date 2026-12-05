//! Accept cumulative usage only from the runner-owned provider session.

use agent_threads::drive::{ClaudeUsageScope, Program, Usage};
use uuid::Uuid;

use super::{Driver, Thread};

impl Thread {
    pub fn set_claude_usage_scope(&mut self, scope: ClaudeUsageScope) {
        if let Driver::Claude(claude) = &mut self.driver {
            claude.set_usage_scope(scope);
        }
    }

    pub(super) fn claude_usage_scope(&self) -> ClaudeUsageScope {
        match &self.driver {
            Driver::Claude(claude) => claude.usage_scope(),
            _ => ClaudeUsageScope::Disabled,
        }
    }

    pub(super) fn track_usage(&mut self, usage: &Usage) {
        let mut incoming = usage.clone();
        let receipt = incoming.provider_session.take();
        incoming.session_total = self.accepts_usage(receipt.as_deref());
        let previous = self
            .row
            .usage
            .as_ref()
            .filter(|previous| previous.session_total);
        if self.row.program == Program::ClaudeCode {
            if !accepts_claude_snapshot(previous, &mut incoming, self.claude_price_floor) {
                return;
            }
            if incoming.session_total && incoming.cost_usd.is_some() {
                self.claude_price_floor = incoming.cost_usd;
            }
        }
        if incoming.session_total || previous.is_none() {
            self.row.usage = Some(incoming);
        }
    }

    fn accepts_usage(&self, receipt: Option<&str>) -> bool {
        if receipt != self.row.session.as_deref() || receipt.is_none() || self.row.lineage.is_some()
        {
            return false;
        }
        match self.row.program {
            Program::Codex => self.row.side_chat_capable,
            Program::ClaudeCode => {
                self.row.provider_address.is_none()
                    && receipt.and_then(|id| Uuid::parse_str(id).ok()) == Some(self.row.id)
                    && self.claude_usage_scope() == ClaudeUsageScope::Attested(self.row.id)
            }
            Program::Grok => false,
        }
    }
}

fn accepts_claude_snapshot(
    previous: Option<&Usage>,
    incoming: &mut Usage,
    price_floor: Option<f64>,
) -> bool {
    if !incoming.session_total {
        return previous.is_none();
    }
    incoming.cost_usd = incoming
        .cost_usd
        .filter(|cost| price_floor.is_none_or(|floor| *cost >= floor));
    let Some(previous) = previous else {
        return true;
    };
    incoming.input >= previous.input
        && incoming.output >= previous.output
        && (incoming.input > previous.input
            || incoming.output > previous.output
            || incoming
                .cost_usd
                .is_some_and(|cost| previous.cost_usd.is_none_or(|old| cost > old)))
}
