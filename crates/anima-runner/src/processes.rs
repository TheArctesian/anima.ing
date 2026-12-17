//! The processes of a run user (K12 Sections 7.5 and 7.6): the supervisor finds each one in
//! `/proc` by its real user and ends it with SIGKILL (the capability KILL), until none is left.

use std::{io, path::Path};

use rustix::process::{Pid, Signal, kill_process};

/// The real user of a process, from the text of `/proc/<pid>/status`.
#[must_use]
pub fn real_user(status: &str) -> Option<u32> {
    let line = status.lines().find_map(|line| line.strip_prefix("Uid:"))?;
    line.split_whitespace().next()?.parse().ok()
}

/// Each process in `proc` whose real user is `user`.
#[must_use]
pub fn of_user(proc: &Path, user: u32) -> Vec<u32> {
    let Ok(entries) = std::fs::read_dir(proc) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().to_str()?.parse::<u32>().ok())
        .filter(|pid| {
            std::fs::read_to_string(proc.join(pid.to_string()).join("status"))
                .ok()
                .and_then(|status| real_user(&status))
                == Some(user)
        })
        .collect()
}

/// Sends SIGKILL to each process of `user`, at most `rounds` times, and says whether none is
/// left. A process that forks between two rounds is found in the next one; the limit of
/// processes of the container bounds the forks.
///
/// # Errors
/// An I/O error other than a process that is already gone.
pub fn end_all(proc: &Path, user: u32, rounds: u32) -> io::Result<bool> {
    for _ in 0..rounds {
        let left = of_user(proc, user);
        if left.is_empty() {
            return Ok(true);
        }
        for pid in left {
            let Some(pid) = i32::try_from(pid).ok().and_then(Pid::from_raw) else {
                continue;
            };
            match kill_process(pid, Signal::KILL) {
                Ok(()) | Err(rustix::io::Errno::SRCH) => {}
                Err(error) => return Err(error.into()),
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    Ok(of_user(proc, user).is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn k12_7_6_the_real_user_is_the_first_figure_of_uid() {
        assert_eq!(real_user("Name:\tx\nUid:\t10100\t0\t0\t0\n"), Some(10_100));
        assert_eq!(real_user("Name:\tx\n"), None);
        assert_eq!(real_user("Uid:\tnobody\n"), None);
    }

    #[test]
    fn k12_7_6_a_fake_proc_names_the_processes_of_one_user() {
        let proc = tempfile::tempdir().expect("a folder");
        for (pid, user) in [(11, 10_100), (12, 10_101), (13, 10_100)] {
            let folder = proc.path().join(pid.to_string());
            std::fs::create_dir(&folder).expect("a folder");
            std::fs::write(
                folder.join("status"),
                format!("Uid:\t{user}\t{user}\t{user}\t{user}\n"),
            )
            .expect("written");
        }
        std::fs::create_dir(proc.path().join("self")).expect("a folder");
        let mut found = of_user(proc.path(), 10_100);
        found.sort_unstable();
        assert_eq!(found, vec![11, 13]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn k12_7_5_each_process_of_the_user_ends() {
        let user = rustix::process::getuid().as_raw();
        let mut child = std::process::Command::new("sleep")
            .arg("30")
            .spawn()
            .expect("a child");
        let pid = child.id();
        let proc = tempfile::tempdir().expect("a folder");
        let folder = proc.path().join(pid.to_string());
        std::fs::create_dir(&folder).expect("a folder");
        std::fs::copy(format!("/proc/{pid}/status"), folder.join("status")).expect("copied");
        assert!(end_all(proc.path(), user, 1).is_ok());
        let status = child.wait().expect("reaped");
        assert!(!status.success(), "the child was killed");
    }
}
