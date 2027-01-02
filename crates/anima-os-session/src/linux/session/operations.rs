//! The one list of console operations. The session publishes it in the unlock reply, so the
//! Python bridge and the page read the same kinds that the session enforces (OS3-R18).

use serde_json::{Map, Value};

/// How the console may run an operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// A read that the page starts by itself; it never holds the page busy.
    Background,
    /// A read that the operator starts; it runs beside other operations.
    Read,
    /// A change; one change runs at a time.
    Change,
    /// A change that needs `confirmed: true`; the text tells the operator what to confirm.
    Destructive(&'static str),
}

impl Kind {
    pub(super) const fn reads(self) -> bool {
        matches!(self, Self::Background | Self::Read)
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Background => "background",
            Self::Read => "read",
            Self::Change => "change",
            Self::Destructive(_) => "destructive",
        }
    }
}

const OPERATIONS: &[(&str, Kind)] = &[
    ("status", Kind::Background),
    ("scan", Kind::Background),
    ("code-attention", Kind::Background),
    ("workloads", Kind::Background),
    ("work-admission", Kind::Background),
    ("data-volumes", Kind::Background),
    ("home", Kind::Background),
    ("jobs", Kind::Background),
    ("drives", Kind::Background),
    ("usage", Kind::Background),
    ("drive-look", Kind::Background),
    ("drive-job", Kind::Background),
    ("drive-plan", Kind::Background),
    ("folders", Kind::Background),
    ("folder-details", Kind::Background),
    ("bring-status", Kind::Background),
    ("bring-sources", Kind::Background),
    ("sharing-list", Kind::Background),
    ("backup-status", Kind::Background),
    ("backup-jobs", Kind::Background),
    ("backup-places", Kind::Background),
    ("backup-plan", Kind::Background),
    ("backup-copies", Kind::Background),
    ("workload-logs", Kind::Background),
    ("workload-build-logs", Kind::Background),
    ("remote-access-status", Kind::Background),
    ("update-status", Kind::Background),
    ("activity", Kind::Read),
    ("backup-files", Kind::Read),
    ("bring-browse", Kind::Read),
    ("bring-probe", Kind::Read),
    ("folder-files", Kind::Read),
    ("backup-people", Kind::Read),
    ("sharing-suggest-password", Kind::Read),
    ("diagnostics", Kind::Read),
    ("displays", Kind::Read),
    ("machine-check", Kind::Read),
    ("maintenance-impact", Kind::Read),
    ("maintenance-status", Kind::Read),
    ("migration-accounts", Kind::Read),
    ("migration-inventory", Kind::Read),
    ("workload-details", Kind::Read),
    ("workload-terminal-target", Kind::Read),
    ("radio-on", Kind::Change),
    ("connect", Kind::Change),
    ("rotate", Kind::Change),
    ("keep-rotation", Kind::Change),
    ("revert", Kind::Change),
    ("sign-in", Kind::Change),
    ("sign-in-poll", Kind::Change),
    ("cancel-sign-in", Kind::Change),
    ("enroll", Kind::Change),
    ("enroll-install", Kind::Change),
    ("enroll-selfhost", Kind::Change),
    ("update-check", Kind::Change),
    ("update-download", Kind::Change),
    ("backup-place-add", Kind::Change),
    ("backup-key-create", Kind::Change),
    ("backup-key-check", Kind::Change),
    ("backup-run", Kind::Change),
    ("backup-run-all", Kind::Change),
    ("backup-cancel", Kind::Change),
    ("backup-restore", Kind::Change),
    ("backup-people-restore", Kind::Change),
    ("backup-test", Kind::Change),
    ("backup-adopt", Kind::Change),
    ("folder-create", Kind::Change),
    ("folder-rename", Kind::Change),
    ("folder-set-limit", Kind::Change),
    ("folder-undelete", Kind::Change),
    ("folder-point-add", Kind::Change),
    ("folder-point-restore", Kind::Change),
    ("folder-make-directory", Kind::Change),
    ("folder-move-file", Kind::Change),
    ("drive-resume", Kind::Change),
    ("bring-start", Kind::Change),
    ("bring-approve", Kind::Change),
    ("bring-pause", Kind::Change),
    ("bring-resume", Kind::Change),
    ("bring-cancel", Kind::Change),
    ("bring-dismiss", Kind::Change),
    ("sharing-person-add", Kind::Change),
    ("sharing-password-set", Kind::Change),
    ("sharing-folders-set", Kind::Change),
    ("sharing-network-set", Kind::Change),
    (
        "drive-erase",
        Kind::Destructive("Confirm erasing this drive first."),
    ),
    (
        "sharing-person-remove",
        Kind::Destructive("Confirm removing this person first."),
    ),
    (
        "sharing-network-clear",
        Kind::Destructive("Confirm that sharing ends for everybody first."),
    ),
    (
        "folder-remove",
        Kind::Destructive("Confirm moving this folder to Removed first."),
    ),
    (
        "folder-purge",
        Kind::Destructive("Confirm erasing this folder and all its files first."),
    ),
    (
        "folder-point-remove",
        Kind::Destructive("Confirm deleting this restore point first."),
    ),
    (
        "folder-file-remove",
        Kind::Destructive("Confirm deleting this from the folder first."),
    ),
    (
        "backup-place-forget",
        Kind::Destructive("Confirm forgetting this backup drive first. Its copies stay on it."),
    ),
    (
        "backup-take-over",
        Kind::Destructive("Confirm that the old server is off and stays off."),
    ),
    (
        "backup-cleanup-agree",
        Kind::Destructive("Confirm that old copies may be deleted."),
    ),
    (
        "remote-access-set",
        Kind::Destructive("Confirm the private remote access change."),
    ),
    (
        "remote-access-retry-defaults",
        Kind::Destructive("Confirm retrying private access setup."),
    ),
    (
        "remote-disconnect",
        Kind::Destructive("Confirm disconnecting current graphical clients."),
    ),
    (
        "restart",
        Kind::Destructive("Confirm the power action first."),
    ),
    (
        "shutdown",
        Kind::Destructive("Confirm the power action first."),
    ),
    (
        "maintenance-drain-begin",
        Kind::Destructive("Confirm the work drain first."),
    ),
    (
        "maintenance-drain-cancel",
        Kind::Destructive("Confirm resuming work on this node."),
    ),
    (
        "maintenance-release",
        Kind::Destructive("Confirm maintenance reconciliation first."),
    ),
    (
        "update-activate",
        Kind::Destructive("Confirm the update restart first."),
    ),
    (
        "update-rollback",
        Kind::Destructive("Confirm the update restart first."),
    ),
    (
        "update-schedule-activation",
        Kind::Destructive("Confirm the activation window first."),
    ),
    (
        "update-cancel-activation",
        Kind::Destructive("Confirm cancelling the activation window first."),
    ),
];

/// The kind of a supported operation; `None` refuses the operation.
pub(super) fn kind(operation: &str) -> Option<Kind> {
    OPERATIONS
        .iter()
        .find(|(name, _)| *name == operation)
        .map(|(_, kind)| *kind)
}

/// Each operation name with the label of its kind, for the bridge and the page.
pub(in crate::linux) fn published() -> Value {
    Value::Object(
        OPERATIONS
            .iter()
            .map(|(name, kind)| ((*name).to_owned(), Value::from(kind.label())))
            .collect::<Map<_, _>>(),
    )
}

#[cfg(test)]
mod tests;
