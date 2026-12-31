//! The table of all quota groups, read once for many volumes.
use super::inconsistent;
use crate::volumes::Count;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    process::Output,
};

/// Each line is `0/300 4096 512 folders/ID/data`. An application can name a volume so that its line
/// looks like one of ours. Two lines for one volume are therefore no count.
pub fn table_of(output: &Output, root: &Path, volumes: Vec<PathBuf>) -> HashMap<PathBuf, Count> {
    if inconsistent(output) || !output.status.success() {
        return HashMap::new();
    }
    let mut found = HashMap::<PathBuf, Option<Count>>::new();
    let inside = |volume: PathBuf| Some((volume.strip_prefix(root).ok()?.to_owned(), volume));
    let wanted: HashMap<_, _> = volumes.into_iter().filter_map(inside).collect();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let Some((path, count)) = line_of(line) else {
            continue;
        };
        // `ID/data` or `ID/points/ID`, below a place that depends on the mount.
        let names: Vec<_> = Path::new(path).iter().collect();
        for length in [2, 3] {
            let last: PathBuf = names[names.len().saturating_sub(length)..].iter().collect();
            if let Some(volume) = wanted.get(&last) {
                let known = found.entry(volume.clone());
                known
                    .and_modify(|count| *count = None)
                    .or_insert(Some(count));
            }
        }
    }
    let sure = found.into_iter();
    sure.filter_map(|(volume, count)| Some((volume, count?)))
        .collect()
}

fn line_of(line: &str) -> Option<(&str, Count)> {
    let mut words = line.split_whitespace();
    words.next()?.strip_prefix("0/")?;
    let (used, alone) = (words.next()?.parse().ok()?, words.next()?.parse().ok()?);
    Some((words.next_back()?, Count { used, alone }))
}

#[cfg(test)]
mod tests {
    use super::{Count, table_of};
    use std::{
        collections::HashMap,
        os::unix::process::ExitStatusExt as _,
        path::Path,
        process::{ExitStatus, Output},
    };

    #[test]
    fn the_counts_of_all_volumes_are_read_from_one_table() {
        let table = "Qgroupid    Referenced    Exclusive   Path \n\
            --------    ----------    ---------   ---- \n\
            0/5              16384        16384   <toplevel>\n\
            0/300             4096          512   folders/a/data\n\
            0/301             8192          100   folders/a/points/p\n\
            0/302             8192          100   folders/a/data/a name points/p\n\
            0/303             9000            1   folders/b/data\n\
            0/304             9000            1   folders/a/data/x folders/b/data\n\
            1/0                  9            9   folders/c/data\n";
        let output = |warning: &str| Output {
            status: ExitStatus::from_raw(0),
            stdout: table.into(),
            stderr: warning.into(),
        };
        let root = Path::new("/persist/folders");
        let wanted = ["a/data", "a/points/p", "b/data", "c/data"].map(|name| root.join(name));
        let read = |warning| table_of(&output(warning), root, wanted.to_vec());
        let count = |used, alone| Count { used, alone };
        // Another volume says that it is the files of b, so their count is not sure.
        let expected = [
            (wanted[0].clone(), count(4096, 512)),
            (wanted[1].clone(), count(8192, 100)),
        ];
        assert_eq!(read(""), HashMap::from(expected));
        assert_eq!(read("WARNING: qgroup data inconsistent"), HashMap::new());
    }
}
