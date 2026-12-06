//! Literal text search over the same pinned files the Code panel may preview.

use std::path::Path;
use std::time::{Duration, Instant};

use agent_threads::control::repositories::SearchHit;
use agent_threads::control::{Outcome, Refusal};
use agent_threads::files::FilePreview;

use super::{PreviewRoot, bounded_walk};

const MAX_QUERY_BYTES: usize = 160;
const MAX_HITS: usize = 40;
const MAX_FILES: usize = 320;
const EXCERPT_BYTES: usize = 240;
const SCAN_TIME: Duration = Duration::from_millis(700);

pub(in crate::threads::runner::calls) fn search(
    root: PreviewRoot,
    folder: &Path,
    private: &Path,
    query: &str,
) -> Outcome {
    let query = query.trim();
    if query.is_empty() || query.len() > MAX_QUERY_BYTES || query.chars().any(char::is_control) {
        return Outcome::Refused {
            why: Refusal::BadValue,
        };
    }
    let Some(private) = std::fs::canonicalize(private).ok() else {
        return unavailable();
    };
    if folder.starts_with(&private) || private.starts_with(folder) {
        return unavailable();
    }
    let Some(top) = root.pinned(folder) else {
        return unavailable();
    };
    let until = Instant::now() + SCAN_TIME;
    let (paths, mut limited) = bounded_walk(&top);
    let mut hits = Vec::new();
    for (index, path) in paths
        .into_iter()
        .filter(|path| !path.folder && !private_name(&path.path))
        .enumerate()
    {
        if index == MAX_FILES || Instant::now() >= until {
            limited = true;
            break;
        }
        let FilePreview::Text { text, truncated } = root.read(folder, &path.path) else {
            continue;
        };
        limited |= truncated;
        for (line, words) in text.lines().enumerate() {
            let Some(at) = words.find(query) else {
                continue;
            };
            if hits.len() == MAX_HITS {
                return Outcome::WorkspaceSearch {
                    hits,
                    limited: true,
                };
            }
            hits.push(SearchHit {
                path: path.path.clone(),
                line: line + 1,
                excerpt: excerpt(words, at),
            });
        }
    }
    Outcome::WorkspaceSearch { hits, limited }
}

fn private_name(path: &str) -> bool {
    path.split('/').any(|part| {
        part.get(..4)
            .is_some_and(|name| name.eq_ignore_ascii_case(".env"))
    })
}

fn excerpt(words: &str, at: usize) -> String {
    let start = words.floor_char_boundary(at.saturating_sub(48));
    let end = words.floor_char_boundary(words.len().min(start + EXCERPT_BYTES));
    let before = if start == 0 { "" } else { "…" };
    let after = if end == words.len() { "" } else { "…" };
    format!("{before}{}{after}", &words[start..end])
}

fn unavailable() -> Outcome {
    Outcome::Refused {
        why: Refusal::CannotChange {
            said: "This registered workspace cannot be searched.".into(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::symlink};

    #[test]
    fn th67_content_search_stays_on_registered_text_and_keeps_line_numbers() {
        let temp = tempfile::tempdir().unwrap();
        let top = temp.path().canonicalize().unwrap();
        let folder = top.join("worktree");
        let private = top.join("private");
        fs::create_dir(&folder).unwrap();
        fs::create_dir(&private).unwrap();
        let outside = private.join("target.txt");
        fs::write(&outside, "literal [match]").unwrap();
        fs::write(
            folder.join("code.rs"),
            "documentation\nQué literal [match]\nnot here\n",
        )
        .unwrap();
        fs::write(folder.join("code.txt"), "not Literal [match]\n").unwrap();
        fs::write(folder.join("ignored.txt"), "literal [match]").unwrap();
        fs::write(folder.join(".gitignore"), "ignored.txt\n").unwrap();
        fs::write(folder.join("binary"), b"\x00literal [match]").unwrap();
        symlink(&outside, folder.join("link.txt")).unwrap();
        fs::hard_link(&outside, folder.join("hard-link.txt")).unwrap();

        let root = PreviewRoot::find(&folder).unwrap();
        let Outcome::WorkspaceSearch { hits, limited } =
            search(root, &folder, &private, "literal [match]")
        else {
            panic!("the registered worktree may be searched");
        };
        assert!(!limited);
        assert_eq!(
            hits,
            [SearchHit {
                path: "code.rs".into(),
                line: 2,
                excerpt: "Qué literal [match]".into()
            }]
        );

        fs::rename(&folder, top.join("old-worktree")).unwrap();
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("replaced.txt"), "literal [match]").unwrap();
        assert!(matches!(
            search(root, &folder, &private, "literal [match]"),
            Outcome::Refused { .. }
        ));
    }
}
