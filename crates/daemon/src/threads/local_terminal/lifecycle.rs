use std::sync::atomic::{AtomicU8, Ordering};

use agent_threads::control::terminal::scripts::ScriptRunStatus;

use super::TerminalKey;

#[derive(Clone, Copy)]
#[repr(u8)]
pub(super) enum StopReason {
    Running,
    Closed,
    Revoked,
    Lost,
}

#[derive(Debug, Default)]
pub(super) struct StopSignal(AtomicU8);

impl StopSignal {
    pub fn request(&self, reason: StopReason) {
        let _ = self.0.compare_exchange(
            StopReason::Running as u8,
            reason as u8,
            Ordering::Relaxed,
            Ordering::Relaxed,
        );
    }

    pub fn stopped(&self) -> bool {
        self.0.load(Ordering::Relaxed) != StopReason::Running as u8
    }

    pub fn reason(&self) -> StopReason {
        match self.0.load(Ordering::Relaxed) {
            value if value == StopReason::Running as u8 => StopReason::Running,
            value if value == StopReason::Closed as u8 => StopReason::Closed,
            value if value == StopReason::Revoked as u8 => StopReason::Revoked,
            _ => StopReason::Lost,
        }
    }
}

impl StopReason {
    pub fn result(self, natural: bool, code: Option<i32>) -> ScriptRunStatus {
        match self {
            Self::Closed => ScriptRunStatus::Closed,
            Self::Revoked => ScriptRunStatus::Revoked,
            Self::Running if natural => code.map_or(ScriptRunStatus::Unconfirmed, |code| {
                ScriptRunStatus::Exited { code }
            }),
            Self::Running | Self::Lost => ScriptRunStatus::Unconfirmed,
        }
    }
}

#[derive(Debug)]
pub(in crate::threads) struct ScriptCompletion {
    pub key: TerminalKey,
    pub status: ScriptRunStatus,
}
