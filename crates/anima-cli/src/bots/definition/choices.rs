//! The closed choices of the bot flags and their K1 enum values.

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub(in crate::bots) enum ProgramArg {
    ClaudeCode,
    Codex,
}

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub(super) enum DayArg {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub(super) enum EventArg {
    Mention,
    Label,
    FailedWorkflowRun,
    IssueOpened,
    PullRequestOpened,
}

impl ProgramArg {
    pub(in crate::bots) const fn k1(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude_code",
            Self::Codex => "codex",
        }
    }
}

impl DayArg {
    pub(super) const fn k1(self) -> &'static str {
        match self {
            Self::Mon => "MONDAY",
            Self::Tue => "TUESDAY",
            Self::Wed => "WEDNESDAY",
            Self::Thu => "THURSDAY",
            Self::Fri => "FRIDAY",
            Self::Sat => "SATURDAY",
            Self::Sun => "SUNDAY",
        }
    }
}

impl EventArg {
    pub(super) const fn k1(self) -> &'static str {
        match self {
            Self::Mention => "MENTION",
            Self::Label => "LABEL",
            Self::FailedWorkflowRun => "FAILED_WORKFLOW_RUN",
            Self::IssueOpened => "ISSUE_OPENED",
            Self::PullRequestOpened => "PULL_REQUEST_OPENED",
        }
    }
}
