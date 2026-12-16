//! The line of a process: its row and the rows of its parents, read one process at a time
//! from `/proc` where the system has it, so that a check of a client starts no `ps` (THR-049).

use std::collections::BTreeMap;

/// The line of `/proc/<pid>/stat`; `None` when the process is gone or the system has no `/proc`.
/// The name of the process is bytes that the process chose, so they are read lossily: the `)`
/// and the number fields after it stay as they are.
#[must_use]
pub fn stat(pid: u32) -> Option<String> {
    let line = std::fs::read(format!("/proc/{pid}/stat")).ok()?;
    Some(String::from_utf8_lossy(&line).into_owned())
}

/// Field `number` of a line of `/proc/<pid>/stat`, counted from 1 as proc(5) counts them: 1 the
/// process ID, 3 the state, 4 the parent, 22 the start time. The name (field 2) may hold spaces
/// and parentheses, so the last `)` ends it; it is not given.
#[must_use]
pub fn stat_field(stat: &str, number: usize) -> Option<&str> {
    let (head, tail) = stat.rsplit_once(')')?;
    if number == 1 {
        return head.split_once(" (").map(|(pid, _)| pid);
    }
    tail.split_whitespace().nth(number.checked_sub(3)?)
}

/// Each process with its parent and its command.
pub type Commands = BTreeMap<u32, (u32, String)>;

/// The checks of a client walk at most 64 parents and read the row of the parent of the last.
const LINE_ROWS: usize = 66;

/// The rows of each of `pids` and of its parents, up to the first process of the system, as
/// `read` gives them; a process that cannot be read ends its line, as a row that `ps` left out.
/// Each line is walked to its own depth, also through rows that an earlier line read.
#[must_use]
pub fn lines(pids: &[u32], read: impl Fn(u32) -> Option<(u32, String)>) -> Commands {
    let mut rows = Commands::new();
    for &start in pids {
        let mut at = start;
        for _ in 0..LINE_ROWS {
            if at <= 1 {
                break;
            }
            let parent = if let Some(&(parent, _)) = rows.get(&at) {
                parent
            } else {
                let Some(row) = read(at) else {
                    break;
                };
                let parent = row.0;
                rows.insert(at, row);
                parent
            };
            at = parent;
        }
    }
    rows
}

/// The parent and the command of `pid` as `ps -o ppid=,command=` shows them: the arguments
/// joined by spaces. `None` when the process is gone or cannot be read.
#[cfg(target_os = "linux")]
#[must_use]
pub fn parent_and_command(pid: u32) -> Option<(u32, String)> {
    let parent = stat_field(&stat(pid)?, 4)?.parse().ok()?;
    let mut line = std::fs::read(format!("/proc/{pid}/cmdline")).ok()?;
    if line.last() == Some(&0) {
        line.pop();
    }
    for byte in &mut line {
        if *byte == 0 {
            *byte = b' ';
        }
    }
    Some((parent, String::from_utf8_lossy(&line).trim().to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thr_049_a_field_of_the_stat_line_is_read_past_a_name_with_parentheses() {
        let line = "4242 (a (b) c) Z 17 4242 4242 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 98765 0";
        assert_eq!(stat_field(line, 1), Some("4242"));
        assert_eq!(stat_field(line, 2), None);
        assert_eq!(stat_field(line, 3), Some("Z"));
        assert_eq!(stat_field(line, 4), Some("17"));
        assert_eq!(stat_field(line, 22), Some("98765"));
        assert_eq!(stat_field("4242 (sleep) S 1 4242", 3), Some("S"));
        assert_eq!(stat_field("not a stat", 3), None);
    }
}
