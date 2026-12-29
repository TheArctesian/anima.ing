//! Looks only at the presence, type and size of the saved sign-in files. It never opens one.
use super::{super::status::read_text, Finding};
use serde::Deserialize;
use std::{fs, io, path::Path};

const WORKSPACES: &str = "/persist/anima-workspaces";
const SAVED: [(&str, &str); 2] = [(".claude", ".credentials.json"), (".codex", "auth.json")];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Workspaces {
    signed_in: usize,
    without: usize,
    damaged: usize,
}

#[derive(Deserialize)]
struct Record {
    phase: String,
}

#[derive(PartialEq)]
enum Saved {
    Present,
    Missing,
    Damaged,
}

pub fn check() -> Finding {
    judge(read(Path::new(WORKSPACES)).ok())
}

fn read(root: &Path) -> io::Result<Workspaces> {
    let mut workspaces = Workspaces::default();
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(workspaces),
        Err(error) => return Err(error),
    };
    for entry in entries {
        let path = entry?.path();
        let Some(workspace) = path
            .file_stem()
            .and_then(|stem| stem.to_str()?.parse::<uuid::Uuid>().ok())
            .filter(|_| {
                path.extension()
                    .is_some_and(|extension| extension == "json")
            })
        else {
            continue;
        };
        let record: Record = serde_json::from_str(&read_text(&path, 1_048_576)?)?;
        if matches!(record.phase.as_str(), "deleting" | "deleted") {
            continue;
        }
        match saved(&root.join("homes").join(workspace.to_string()))? {
            Saved::Present => workspaces.signed_in += 1,
            Saved::Missing => workspaces.without += 1,
            Saved::Damaged => workspaces.damaged += 1,
        }
    }
    Ok(workspaces)
}

fn saved(home: &Path) -> io::Result<Saved> {
    let mut result = Saved::Missing;
    for (folder, file) in SAVED {
        // The agent owns its home, so a link there must not lead this check to another place.
        let folder = home.join(folder);
        if !look(&folder)?.is_some_and(|found| found.is_dir()) {
            continue;
        }
        match look(&folder.join(file))? {
            Some(found) if found.is_file() && found.len() > 0 => return Ok(Saved::Present),
            Some(_) => result = Saved::Damaged,
            None => {}
        }
    }
    Ok(result)
}

fn look(path: &Path) -> io::Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(found) => Ok(Some(found)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn judge(workspaces: Option<Workspaces>) -> Finding {
    match workspaces {
        None => Finding::unchecked("The agent workspaces could not be read."),
        Some(Workspaces { damaged: 1.., .. }) => Finding::problem(
            "The saved sign-in of an agent is damaged. Open the agent in Anima and sign in again.",
        ),
        Some(Workspaces {
            without: without @ 1..,
            ..
        }) => Finding::unchecked(format!(
            "Agent workspaces without a saved sign-in: {without}. They can use a sign-in that your hub shares, which this check cannot see. If an agent asks, sign in from Anima."
        )),
        Some(Workspaces { signed_in: 0, .. }) => {
            Finding::unchecked("There is no agent workspace yet, so there is no sign-in to check.")
        }
        Some(_) => Finding::ok(
            "Every agent workspace has a saved sign-in. This check does not test it with the provider.",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::{super::State, Workspaces, judge, read};
    use std::{fs, os::unix::fs::symlink, path::Path};

    fn workspace(root: &Path, number: u8, phase: &str) -> std::path::PathBuf {
        let id = uuid::Uuid::from_bytes([number; 16]).to_string();
        fs::write(
            root.join(format!("{id}.json")),
            format!(r#"{{"phase":"{phase}"}}"#),
        )
        .unwrap();
        let home = root.join("homes").join(id);
        fs::create_dir_all(home.join(".claude")).unwrap();
        home
    }

    #[test]
    fn only_saved_sign_ins_for_every_workspace_are_ok() {
        let workspaces = |signed_in, without, damaged| {
            Some(Workspaces {
                signed_in,
                without,
                damaged,
            })
        };
        assert_eq!(judge(workspaces(2, 0, 0)).state, State::Ok);
        assert_eq!(judge(workspaces(2, 1, 1)).state, State::Problem);
        assert_eq!(judge(workspaces(2, 1, 0)).state, State::CouldNotCheck);
        assert_eq!(judge(workspaces(0, 0, 0)).state, State::CouldNotCheck);
        assert_eq!(judge(None).state, State::CouldNotCheck);
    }

    #[test]
    fn a_workspace_counts_by_its_own_regular_file_and_a_deleted_one_does_not_count() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        assert_eq!(read(&root.join("absent")).unwrap(), Workspaces::default());
        let claude = workspace(root, 1, "running").join(".claude/.credentials.json");
        fs::write(&claude, "synthetic").unwrap();
        fs::write(
            workspace(root, 2, "stopped").join(".claude/.credentials.json"),
            "",
        )
        .unwrap();
        let linked = workspace(root, 3, "running");
        symlink(claude.parent().unwrap(), linked.join(".codex")).unwrap();
        workspace(root, 4, "deleted");
        let expected = Workspaces {
            signed_in: 1,
            without: 1,
            damaged: 1,
        };
        assert_eq!(read(root).unwrap(), expected);
    }

    #[test]
    fn an_unreadable_record_stops_the_count() {
        let folder = tempfile::tempdir().unwrap();
        workspace(folder.path(), 1, "running");
        let id = uuid::Uuid::from_bytes([2; 16]);
        fs::write(folder.path().join(format!("{id}.json")), "{").unwrap();
        assert!(read(folder.path()).is_err());
    }
}
