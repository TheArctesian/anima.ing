//! The real files behind the paths of a permission request. A repository can name a file of the
//! person with a link, and a program says only the name of the link.

use std::path::{Path, PathBuf};

use agent_threads::drive::DriveEvent;
use serde_json::Value;

/// The most paths of one request that are looked up, and the most links that one path follows.
const MOST: usize = 32;

/// Puts the real file of each path that is a link before the words of a request, so that a long text
/// never cuts it off. `line` is the line of the program that the events came from.
pub fn named(events: &mut [DriveEvent], line: Option<&Value>, folder: &Path) {
    let request = events.iter_mut().find_map(|event| match event {
        DriveEvent::Request(request) => Some(request),
        _ => None,
    });
    let (Some(request), Some(line)) = (request, line) else {
        return;
    };
    let tool = &line["params"]["toolCall"];
    let list = |name: &str| tool[name].as_array().into_iter().flatten();
    let mut real: Vec<PathBuf> = list("locations")
        .chain(list("content"))
        .filter_map(|place| place["path"].as_str())
        .take(MOST)
        .filter_map(|path| behind(Path::new(path), folder))
        .collect();
    real.sort();
    real.dedup();
    for file in real {
        let line = format!(
            "This goes through a link. The real file is {:?}.",
            file.to_string_lossy()
        );
        request.subject = agent_threads::held(
            &format!("{line}\n{}", request.subject),
            agent_threads::MAX_OUTPUT,
        );
    }
}

/// The real file of `path`, when a link below `folder` or anywhere in a different path leads to it.
fn behind(path: &Path, folder: &Path) -> Option<PathBuf> {
    let path = folder.join(path);
    let real = real(&path, MOST);
    // The folder itself can be below a link, and the person knows where it is.
    let expected = path
        .strip_prefix(folder)
        .ok()
        .and_then(|below| Some(folder.canonicalize().ok()?.join(below)))
        .unwrap_or(path);
    (real != expected).then_some(real)
}

/// `path` with each link followed, also one to a file that is not there yet.
fn real(path: &Path, left: usize) -> PathBuf {
    if let Ok(real) = path.canonicalize() {
        return real;
    }
    let (Some(above), Some(name)) = (path.parent(), path.file_name()) else {
        return path.to_owned();
    };
    let here = real(above, left).join(name);
    match std::fs::read_link(&here) {
        Ok(target) if left > 0 => real(&here.with_file_name("").join(target), left - 1),
        _ => here,
    }
}

#[cfg(test)]
mod tests;
