//! Copy the boot files of the proven system to the new drive, with the program of the updater.
use std::{
    fs, io,
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use anima_os_disks::disks::Disk;
use serde::Deserialize;

use super::super::{super::refusal::Result, failure, watch};

/// The program that copies the boot files, with its arguments. `os/modules/drives.nix` sets it.
const COPY: &str = "ANIMA_BOOT_COPY";
/// A system on trial must first prove itself or go back.
const COPY_LIMIT: Duration = Duration::from_secs(3600);
const COPY_PAUSE: Duration = Duration::from_secs(30);

/// Copy the boot files, and look that they are there.
pub fn copy(target: &Disk) -> Result<()> {
    let deadline = Instant::now() + COPY_LIMIT;
    loop {
        let guard = watch::maintenance()?;
        match run()? {
            Copied::Done => break,
            Copied::Later if Instant::now() < deadline => {}
            Copied::Later | Copied::Failed => return Err(failure::BOOT_COPY.into()),
        }
        drop(guard);
        thread::sleep(COPY_PAUSE);
    }
    if super::with(target, starts)? {
        Ok(())
    } else {
        Err(failure::BOOT_COPY.into())
    }
}

/// A loader and at least one entry.
fn starts(folder: &Path) -> io::Result<bool> {
    let loader = fs::metadata(folder.join("EFI/BOOT/BOOTX64.EFI"));
    let entries = fs::read_dir(folder.join("loader/entries"));
    let (Ok(loader), Ok(entries)) = (loader, entries) else {
        return Ok(false);
    };
    let mut found = false;
    for entry in entries {
        found |= entry?.path().extension().is_some_and(|kind| kind == "conf");
    }
    Ok(found && loader.len() > 0)
}

#[derive(Debug, PartialEq, Eq)]
enum Copied {
    Done,
    /// The running system is on trial, or an update is at work.
    Later,
    Failed,
}

/// The one place that knows the copy command.
fn run() -> crate::Result<Copied> {
    let wanted = std::env::var(COPY).unwrap_or_default();
    let mut words = wanted.split_whitespace();
    let Some(program) = words.next() else {
        eprintln!("anima-os-storage: {COPY} names no program");
        return Ok(Copied::Failed);
    };
    let output = Command::new(program)
        .args(words)
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .output()?;
    Ok(answer(output.status.code(), &output.stdout))
}

/// `anima-os-update boot-copy` ends with 0 also when there was no drive to copy to, and with 3 or
/// 4 when it must wait.
fn answer(code: Option<i32>, output: &[u8]) -> Copied {
    #[derive(Deserialize)]
    struct Answer {
        value: Value,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Value {
        boot_copy: String,
    }
    match code {
        Some(0) => match serde_json::from_slice::<Answer>(output) {
            Ok(answer) if matches!(answer.value.boot_copy.as_str(), "copied" | "unchanged") => {
                Copied::Done
            }
            _ => Copied::Failed,
        },
        Some(3 | 4) => Copied::Later,
        _ => Copied::Failed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_copy_that_was_made_counts() {
        let said = |what: &str| format!(r#"{{"ok":true,"value":{{"bootCopy":"{what}"}}}}"#);
        for done in ["copied", "unchanged"] {
            assert_eq!(answer(Some(0), said(done).as_bytes()), Copied::Done);
        }
        for not in ["one-drive", "drive-missing"] {
            assert_eq!(answer(Some(0), said(not).as_bytes()), Copied::Failed);
        }
        assert_eq!(answer(Some(0), b""), Copied::Failed);
        assert_eq!(answer(Some(3), b""), Copied::Later);
        assert_eq!(answer(Some(4), b""), Copied::Later);
        assert_eq!(answer(Some(1), said("copied").as_bytes()), Copied::Failed);
        assert_eq!(answer(None, b""), Copied::Failed);
    }

    #[test]
    fn a_drive_with_no_loader_or_no_entry_cannot_start() {
        let folder = std::env::temp_dir().join(format!("anima-boot-{}", std::process::id()));
        fs::create_dir_all(folder.join("EFI/BOOT")).expect("a folder");
        fs::create_dir_all(folder.join("loader/entries")).expect("a folder");
        let loader = folder.join("EFI/BOOT/BOOTX64.EFI");
        fs::write(&loader, "MZ").expect("a loader");
        assert!(!starts(&folder).expect("a look"));
        fs::write(folder.join("loader/entries/a.conf"), "title").expect("an entry");
        assert!(starts(&folder).expect("a look"));
        fs::write(&loader, "").expect("an empty loader");
        assert!(!starts(&folder).expect("a look"));
        fs::remove_dir_all(&folder).expect("an empty folder");
    }
}
