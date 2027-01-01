//! Why a job ended, and what a person can do. In each case the server goes on with the drive that
//! has the files.
use super::super::{
    decision::{Problem, Step},
    record::Failure,
    refusal::{Error, Refusal},
};

pub const NOT_STARTED: Refusal = Refusal::new(
    "not-started",
    "The job could not be started. Nothing was erased. Make a new plan.",
);
pub const DAMAGED: Refusal = Refusal::new(
    "damaged-files",
    "Some files are damaged on both drives, so there are not two good copies. Look in the system log for their names, restore or delete them, then go on with the job.",
);
const CHECK_UNFINISHED: Refusal = Refusal::new(
    "check-failed",
    "The comparison of the two drives did not end well, or a drive had errors each time. Look at the health of the drives, then compare them again.",
);
pub const BOOT_COPY: Refusal = Refusal::new(
    "boot-copy-failed",
    "The files are on both drives, but the computer cannot start from the new drive yet. Go on with the job to try again.",
);
pub const MARK: Refusal = Refusal::new(
    "boot-partition",
    "The boot partition of a system drive cannot be written. Check that drive.",
);
const NO_LOADER_WORD: Refusal = Refusal::new(
    "no-loader-word",
    "This computer does not tell the system from which drive it started, so it could not start with two drives. The server goes on with one drive.",
);
const ABSENT: Refusal = Refusal::new(
    "new-drive-absent",
    "The new drive is not connected. The server works on the other drive. Connect it, then make a new plan.",
);
const CHANGED: Refusal = Refusal::new(
    "new-drive-changed",
    "The new drive is in use or holds something that was not there when the plan was confirmed, so it was not erased. Make a new plan.",
);
pub const TARGET_LOST: Refusal = Refusal::new(
    "new-drive-lost",
    "The new drive stopped working. The server works on the other drive. Check the cable or use another drive, then plan to replace it.",
);
const SOURCE_LOST: Refusal = Refusal::new(
    "old-drive-lost",
    "The first drive stopped working. The server goes on with what the new drive holds, which may not be able to start the computer yet. Do not restart. Make a backup now, and connect the first drive again if you can.",
);
const SOURCE_NEEDED: Refusal = Refusal::new(
    "old-drive-needed",
    "The first drive stopped working before every file had a copy on the new one. The server cannot write now. Connect the first drive again, then restart.",
);
const MEMBER_LOST: Refusal = Refusal::new(
    "drive-lost",
    "One of the two drives is not there, so the copies cannot be compared. Plan to replace it.",
);
const NOT_MIRRORED: Refusal = Refusal::new(
    "not-mirrored",
    "Not everything could get a second copy, most likely because too little space is free. Free some space, then go on with the job.",
);
const REPEATED: Refusal = Refusal::new(
    "no-progress",
    "The new drive could not be filled. Look in the system log, check the new drive, then make a new plan.",
);
/// The kernel stops all writes when it cannot write to two drives at once: the lost one and the one
/// that a repair fills.
const SERVER_READ_ONLY: Refusal = Refusal::new(
    "server-read-only",
    "The new drive was lost, and the server cannot save anything until it restarts. Files that were saved before are on the other drive. Restart the server.",
);
const STOPPED_SAVING: Refusal = Refusal::new(
    "server-read-only",
    "The server had an error with its drives and cannot save anything until it restarts. Files that were saved before are still there. Restart the server.",
);

impl Refusal {
    pub fn record(self) -> Failure {
        Failure {
            code: self.code.to_owned(),
            message: self.message.to_owned(),
        }
    }
}

pub fn of_problem(problem: Problem) -> Refusal {
    match problem {
        Problem::NoLoaderWord => NO_LOADER_WORD,
        Problem::TargetAbsent => ABSENT,
        Problem::TargetChanged => CHANGED,
        Problem::TargetLost => TARGET_LOST,
        Problem::SourceLost => SOURCE_LOST,
        Problem::SourceNeeded => SOURCE_NEEDED,
        Problem::MemberLost => MEMBER_LOST,
    }
}

/// The drive that the system cannot use, when it takes no more writes.
#[derive(Clone, Copy)]
pub enum Gone {
    New,
    First,
    Unknown,
}

/// A restart is only good advice while the drive that has every file is here.
pub fn of_read_only(gone: Gone) -> Refusal {
    match gone {
        Gone::New => SERVER_READ_ONLY,
        Gone::First => SOURCE_NEEDED,
        Gone::Unknown => STOPPED_SAVING,
    }
}

/// A step that was done several times and is still the next one.
pub fn repeated(step: Step) -> Refusal {
    match step {
        Step::Balance | Step::AwaitBalance | Step::ResumeBalance => NOT_MIRRORED,
        Step::Scrub => CHECK_UNFINISHED,
        Step::CopyBoot => BOOT_COPY,
        _ => REPEATED,
    }
}

pub fn of(error: Error) -> Failure {
    match error {
        Error::Refused(refusal) | Error::Stale(refusal) => refusal.record(),
        Error::Usage(message) | Error::Busy(message) => Refusal::new("busy", message).record(),
        Error::Failed(error) => {
            // The name of a program is for the journal, not for the person who reads the answer.
            eprintln!("anima-os-storage: {error}");
            let why = match error {
                crate::Error::Refused(why) => why,
                _ => "A step of the job did not work. The system log says why.",
            };
            Failure {
                code: "step-failed".to_owned(),
                message: format!("{why} The server works on the drive that holds the files."),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_message_has_a_command_or_the_name_of_a_program() {
        let messages = [
            NOT_STARTED,
            NO_LOADER_WORD,
            DAMAGED,
            CHECK_UNFINISHED,
            BOOT_COPY,
            MARK,
            ABSENT,
            CHANGED,
            TARGET_LOST,
            SOURCE_LOST,
            SOURCE_NEEDED,
            MEMBER_LOST,
            NOT_MIRRORED,
            REPEATED,
            SERVER_READ_ONLY,
            STOPPED_SAVING,
        ]
        .map(|refusal| refusal.record().message);
        let failed = of(crate::Error::Command("sfdisk").into()).message;
        for message in messages.iter().chain([&failed]) {
            for word in ["`", "anima-os", "sfdisk", "btrfs", "--"] {
                assert!(!message.contains(word), "{message}");
            }
        }
    }
}
