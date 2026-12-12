//! The checks of "done" of a report (THR-202), made away from the loop of the runner. No check
//! runs a command of an agent: a file is read as bytes, and a fact of Git is asked of the Git
//! engine of the runner with commit IDs only. A check that cannot be made here says why.

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use agent_threads::tree::{DoneCheck, Found};
use uuid::Uuid;

use crate::threads::git::status::Fact;
use crate::threads::git::{Engine, Target};

/// The longest time of one check.
const CHECK_TIME: Duration = Duration::from_secs(30);

/// The most bytes of a file that a check reads.
const MOST_READ: u64 = 1024 * 1024;

/// What the checks of one report may read.
pub(super) struct Place {
    /// The folder of the child.
    pub folder: PathBuf,
    /// The Git engine with the worktree of the child, when the child works in one.
    pub git: Option<(Engine, Uuid, String)>,
    /// The person approved the work of the child since its report before.
    pub approved: bool,
}

/// Each check of `checks` with what was found, in their order.
pub(super) async fn found(checks: Vec<DoneCheck>, place: Place) -> Vec<(DoneCheck, Found)> {
    let mut found = Vec::with_capacity(checks.len());
    for check in checks {
        let one = tokio::time::timeout(CHECK_TIME, one(&check, &place))
            .await
            .unwrap_or_else(|_| Found::NotChecked("it did not end in 30 seconds".to_owned()));
        found.push((check, one));
    }
    found
}

async fn one(check: &DoneCheck, place: &Place) -> Found {
    match check {
        DoneCheck::PersonApproved if place.approved => Found::Passed,
        DoneCheck::PersonApproved => {
            Found::Failed("no person approved the work since the report before".to_owned())
        }
        DoneCheck::PullRequestChecks { .. } => Found::NotChecked(
            "the runner of this computer cannot read the checks of a pull request".to_owned(),
        ),
        DoneCheck::FileHolds { path, text } => {
            let (folder, path, text) = (place.folder.clone(), path.clone(), text.clone());
            tokio::task::spawn_blocking(move || file_holds(&folder, &path, text.as_bytes()))
                .await
                .unwrap_or_else(|_| Found::NotChecked("the file could not be read".to_owned()))
        }
        DoneCheck::BranchMerged { branch, into } => {
            git_fact(place, Fact::Merged { branch, into }, "it is not merged").await
        }
        DoneCheck::CommitAfterBase { base } => {
            git_fact(
                place,
                Fact::AfterBase { base },
                "the commit is not after it",
            )
            .await
        }
    }
}

async fn git_fact(place: &Place, fact: Fact<'_>, no: &str) -> Found {
    let Some((engine, thread, repository)) = &place.git else {
        return Found::NotChecked("the child does not work in a worktree of the runner".to_owned());
    };
    let target = Target {
        thread: *thread,
        repository,
    };
    match engine.fact(target, fact).await {
        Ok(Some(true)) => Found::Passed,
        Ok(Some(false)) => Found::Failed(no.to_owned()),
        Ok(None) => Found::Failed("a branch that it names is not in the repository".to_owned()),
        // The words of `git` can hold text of the repository: only the fact is said.
        Err(_) => Found::NotChecked("Git could not read it".to_owned()),
    }
}

/// Whether the file `path` inside `folder` holds `text`. A path that leaves the folder, also by
/// a link, is a fail; so is a file with a second name, which can be a hard link to a file
/// outside. The folder is checked again on the file that was opened, so a link swapped in after
/// the first look cannot lead outside; a pipe or a device is never waited on. Only the first
/// [`MOST_READ`] bytes are read.
fn file_holds(folder: &Path, path: &str, text: &[u8]) -> Found {
    if text.is_empty() || !agent_threads::tree::path_ok(path) {
        // The parse refuses both; a record written by hand must not reach `windows(0)`.
        return Found::NotChecked(
            "the check names no text or no path inside the folder".to_owned(),
        );
    }
    let Ok(folder) = std::fs::canonicalize(folder) else {
        return Found::NotChecked("the folder of the child is not there".to_owned());
    };
    let opened = match open_inside(&folder, path) {
        Ok(opened) => opened,
        Err(found) => return found,
    };
    let mut bytes = Vec::new();
    if opened.take(MOST_READ + 1).read_to_end(&mut bytes).is_err() {
        return Found::Failed("the file cannot be read".to_owned());
    }
    if bytes.len() as u64 > MOST_READ {
        return Found::NotChecked("the file is larger than 1 MiB".to_owned());
    }
    if bytes.windows(text.len()).any(|window| window == text) {
        Found::Passed
    } else {
        Found::Failed("the file does not hold the text".to_owned())
    }
}

/// The file `path` inside the real folder `folder`, opened for its read: a file with one name
/// whose opened path is inside the folder; else what the check found.
fn open_inside(folder: &Path, path: &str) -> Result<std::fs::File, Found> {
    use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _};
    let failed = |why: &str| Err(Found::Failed(why.to_owned()));
    // A first look, so that nothing outside is opened when no link is swapped in.
    let Ok(file) = std::fs::canonicalize(folder.join(path)) else {
        return failed("the file is not there");
    };
    if !file.starts_with(folder) {
        return failed("the path leaves the folder of the child");
    }
    let flags = rustix::fs::OFlags::NONBLOCK | rustix::fs::OFlags::NOCTTY;
    let opened = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(flags.bits().cast_signed())
        .open(&file);
    let Ok(opened) = opened else {
        return failed("the file is not there");
    };
    let Ok(meta) = opened.metadata() else {
        return failed("the file cannot be read");
    };
    if !meta.is_file() {
        return failed("it is not a file");
    }
    match opened_path(&opened) {
        Some(file) if file.starts_with(folder) => {}
        Some(_) => return failed("the path leaves the folder of the child"),
        None => return Err(Found::NotChecked("the file could not be placed".to_owned())),
    }
    if meta.nlink() > 1 {
        return failed("the file has more than one name");
    }
    Ok(opened)
}

/// The real path of the file that `file` opened, as the system keeps it.
fn opened_path(file: &std::fs::File) -> Option<PathBuf> {
    #[cfg(target_os = "linux")]
    {
        use std::os::fd::AsRawFd as _;
        std::fs::read_link(format!("/proc/self/fd/{}", file.as_raw_fd())).ok()
    }
    #[cfg(target_vendor = "apple")]
    {
        use std::os::unix::ffi::OsStringExt as _;
        let path = rustix::fs::getpath(file).ok()?;
        Some(PathBuf::from(std::ffi::OsString::from_vec(
            path.into_bytes(),
        )))
    }
    #[cfg(not(any(target_os = "linux", target_vendor = "apple")))]
    {
        let _ = file;
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{Found, file_holds};

    #[test]
    fn thr_202_a_file_check_reads_only_inside_the_folder_of_the_child() {
        let root = tempfile::tempdir().expect("a folder");
        let child = root.path().join("child");
        std::fs::create_dir_all(child.join("docs")).expect("folders");
        std::fs::write(child.join("docs/a.md"), "say hello there").expect("a file");
        std::fs::write(root.path().join("secret"), "hello").expect("a file outside");
        std::os::unix::fs::symlink(root.path().join("secret"), child.join("link")).expect("a link");
        assert_eq!(file_holds(&child, "docs/a.md", b"hello"), Found::Passed);
        assert!(matches!(
            file_holds(&child, "docs/a.md", b"bye"),
            Found::Failed(_)
        ));
        assert!(matches!(
            file_holds(&child, "missing", b"x"),
            Found::Failed(_)
        ));
        assert_eq!(
            file_holds(&child, "link", b"hello"),
            Found::Failed("the path leaves the folder of the child".to_owned())
        );
        assert!(matches!(file_holds(&child, "docs", b"x"), Found::Failed(_)));
        // A record changed by hand: no text, or a path that leaves the folder.
        assert!(matches!(
            file_holds(&child, "docs/a.md", b""),
            Found::NotChecked(_)
        ));
        assert!(matches!(
            file_holds(&child, "../secret", b"hello"),
            Found::NotChecked(_)
        ));
    }

    #[test]
    fn th84s_a_pipe_in_the_folder_of_the_child_never_stops_the_check() {
        let root = tempfile::tempdir().expect("a folder");
        let child = root.path().to_owned();
        let made = std::process::Command::new("mkfifo")
            .arg(child.join("pipe"))
            .status()
            .expect("mkfifo runs");
        assert!(made.success());
        let (sent, got) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = sent.send(file_holds(&child, "pipe", b"x"));
        });
        let found = got
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("the check of a pipe with no writer ends at once");
        assert!(matches!(found, Found::Failed(_)), "{found:?}");
    }

    #[test]
    fn th84s_a_second_name_of_a_file_outside_the_folder_is_not_read() {
        let root = tempfile::tempdir().expect("a folder");
        let child = root.path().join("child");
        std::fs::create_dir_all(&child).expect("the child");
        std::fs::write(root.path().join("secret"), "hello").expect("a file outside");
        std::fs::hard_link(root.path().join("secret"), child.join("named")).expect("a link");
        assert_eq!(
            file_holds(&child, "named", b"hello"),
            Found::Failed("the file has more than one name".to_owned())
        );
    }
}
