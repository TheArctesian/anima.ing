//! The vendor terms rows of the agent programs that Anima.ing starts. The table of BOT-038
//! (docs/proposals/bots.md) owns the facts: change both in one commit.

#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::Enum;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "AgentTermsProgram", rename_items = "snake_case")]
pub enum Program {
    ClaudeCode,
    Codex,
    Grok,
    Copilot,
    Opencode,
}

impl Program {
    pub(super) const ALL: [Self; 5] = [
        Self::ClaudeCode,
        Self::Codex,
        Self::Grok,
        Self::Copilot,
        Self::Opencode,
    ];

    pub(super) const fn word(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude_code",
            Self::Codex => "codex",
            Self::Grok => "grok",
            Self::Copilot => "copilot",
            Self::Opencode => "opencode",
        }
    }

    pub(super) const fn row(self) -> &'static Row {
        match self {
            Self::ClaudeCode => &CLAUDE_CODE,
            Self::Codex => &CODEX,
            Self::Grok => &GROK,
            Self::Copilot => &COPILOT,
            Self::Opencode => &OPENCODE,
        }
    }
}

impl From<agent_threads::drive::Program> for Program {
    fn from(program: agent_threads::drive::Program) -> Self {
        match program {
            agent_threads::drive::Program::ClaudeCode => Self::ClaudeCode,
            agent_threads::drive::Program::Codex => Self::Codex,
            agent_threads::drive::Program::Grok => Self::Grok,
            agent_threads::drive::Program::Copilot => Self::Copilot,
            agent_threads::drive::Program::Opencode => Self::Opencode,
        }
    }
}

impl From<super::super::remote::Program> for Program {
    fn from(program: super::super::remote::Program) -> Self {
        match program {
            super::super::remote::Program::ClaudeCode => Self::ClaudeCode,
            super::super::remote::Program::Codex => Self::Codex,
        }
    }
}

/// May a third-party app start the vendor's own program with the person's own login?
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "AgentTermsVerdict", rename_items = "snake_case")]
pub enum Verdict {
    Allowed,
    Restricted,
    Unclear,
}

impl Verdict {
    pub(super) const fn word(self) -> &'static str {
        match self {
            Self::Allowed => "allowed",
            Self::Restricted => "restricted",
            Self::Unclear => "unclear",
        }
    }
}

pub(super) struct Row {
    pub program: Program,
    /// Who receives the messages of the agent.
    pub vendor: &'static str,
    pub verdict: Verdict,
    /// The day of the last check, `YYYY-MM-DD`.
    pub checked: &'static str,
    /// The cell "Reading usage and limits", in one word.
    pub usage: &'static str,
    pub url: &'static str,
}

impl Row {
    /// Names what the person confirmed: the verdict, the day and the usage cell (THR-233).
    pub(super) fn revision(&self) -> String {
        format!("{}/{}/{}", self.checked, self.verdict.word(), self.usage)
    }
}

const CLAUDE_CODE: Row = Row {
    program: Program::ClaudeCode,
    vendor: "Anthropic",
    verdict: Verdict::Restricted,
    checked: "2026-11-29",
    usage: "documented",
    url: "https://code.claude.com/docs/en/legal-and-compliance",
};
const CODEX: Row = Row {
    program: Program::Codex,
    vendor: "OpenAI",
    verdict: Verdict::Restricted,
    checked: "2026-11-29",
    usage: "documented",
    url: "https://openai.com/policies/row-terms-of-use/",
};
const GROK: Row = Row {
    program: Program::Grok,
    vendor: "xAI",
    verdict: Verdict::Allowed,
    checked: "2026-11-29",
    usage: "not_used",
    url: "https://x.ai/legal/terms-of-service",
};
const COPILOT: Row = Row {
    program: Program::Copilot,
    vendor: "GitHub",
    verdict: Verdict::Unclear,
    checked: "2027-01-01",
    usage: "not_used",
    url: "https://docs.github.com/en/site-policy/github-terms/github-terms-for-additional-products-and-features",
};
const OPENCODE: Row = Row {
    program: Program::Opencode,
    vendor: "OpenCode",
    verdict: Verdict::Allowed,
    checked: "2027-01-01",
    usage: "not_used",
    url: "https://opencode.ai/legal/terms-of-service",
};
