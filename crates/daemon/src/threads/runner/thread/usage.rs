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
            Program::Grok | Program::Copilot | Program::Opencode => false,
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

// Leave room for a prompt, tools and generated output. The native agents
// keep their launch configuration, so guard the change before routing data.
fn near_limit(used: Option<u64>, window: u32) -> bool {
    used.is_some_and(|n| n.saturating_mul(5) >= 4 * u64::from(window))
}

impl Thread {
    fn compact_advice(&self) -> &'static str {
        match self.row.program {
            Program::ClaudeCode => "Send /compact in Claude Code or choose a larger model.",
            _ => "Run Compact in Codex or choose a larger model.",
        }
    }

    pub(in crate::threads::runner) fn prepare_window(
        &mut self,
        tokens: Option<u32>,
    ) -> Result<(), agent_threads::control::Refusal> {
        let used = self.row.usage.as_ref().and_then(|u| u.context);
        if let Some(window) = tokens
            && near_limit(used, window)
        {
            return Err(agent_threads::control::Refusal::CannotChange {
                said: format!(
                    "This conversation already uses at least 80% of the selected model’s {window}-token window. {}",
                    self.compact_advice()
                ),
            });
        }
        self.asked.selecting = Some(super::settings::LocalWindow { tokens });
        Ok(())
    }

    pub(in crate::threads::runner) fn finish_window(&mut self, accepted: bool) {
        if let Some(selected) = self.asked.selecting.take()
            && accepted
        {
            self.asked.selected = Some(selected);
            if let Some(usage) = self.row.usage.as_mut() {
                usage.window = selected.tokens.map(u64::from);
            }
        }
    }

    pub(super) fn local_usage(
        &self,
        event: &mut agent_threads::drive::DriveEvent,
    ) -> Option<super::Step> {
        use agent_threads::drive::DriveEvent;
        let DriveEvent::Usage { usage } = event else {
            return None;
        };
        if !self.row.uses_local_model() {
            return None;
        }
        let selected = self.asked.selected?;
        usage.window = selected.tokens.map(u64::from);
        let window = selected.tokens?;
        let prior = self.row.usage.as_ref().and_then(|u| u.context);
        if !near_limit(usage.context, window) || near_limit(prior, window) {
            return None;
        }
        let advice = self.compact_advice();
        Some(super::said(DriveEvent::Notice {
            text: format!(
                "This conversation has reached 80% of the local model’s {window}-token window. {advice}"
            ),
        }))
    }
}
