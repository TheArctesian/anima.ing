//! Resolve only directory IDs previously offered by this device. No hub path input.
use super::private_file;
#[cfg(unix)]
use super::{AtFlags, FileType, fs, open};
use crate::{hub::answer::Answer, runtime::HubTarget};
use daemon_core::wire::{
    FolderPolicy,
    directory::{Exchange, Message, PAGE, Page, Request},
    folder_id,
};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::sync::watch;

const INDEX: &str = "storage-directory-index";
const CAP: usize = 2048;

fn paths(home: &Path) -> Option<Vec<String>> {
    let Some(bytes) = private_file::read_within(&home.join(INDEX), CAP * 2052).ok()? else {
        return Some(vec![]);
    };
    let paths: Vec<String> = serde_json::from_slice(&bytes).ok()?;
    (paths.len() <= CAP && paths.iter().all(|p| allowed(p))).then_some(paths)
}

pub(super) fn allowed(path: &str) -> bool {
    path.len() <= 1024
        && path.matches('/').count() <= 64
        && path.starts_with('/')
        && !path.chars().any(char::is_control)
        && path
            .split('/')
            .skip(1)
            .all(|s| !matches!(s, "" | "." | ".."))
        && !["/proc", "/sys", "/dev"]
            .iter()
            .any(|p| Path::new(path).starts_with(p))
}

fn overlaps(list: &[String], path: &str) -> bool {
    list.iter()
        .any(|s| Path::new(s).starts_with(path) || Path::new(path).starts_with(s))
}

pub(super) fn include_selected(
    home: &Path,
    policy: &FolderPolicy,
    defaults: Vec<String>,
) -> Vec<String> {
    let Some(ids) = &policy.selected else {
        return defaults;
    };
    let mut catalog = paths(home).unwrap_or_default();
    for chain in &policy.recovery {
        if let Some(key) = chain.last()
            && !catalog
                .iter()
                .chain(&defaults)
                .any(|p| folder_id(p) == *key)
            && let Some(path) = recover(chain)
        {
            catalog.push(path);
        }
    }
    let mut result = Vec::new();
    for id in ids {
        if let Some(path) = defaults
            .iter()
            .chain(&catalog)
            .find(|p| folder_id(p) == *id)
            && !overlaps(&result, path)
        {
            result.push(path.clone());
        }
    }
    for path in defaults {
        if result.len() < 10 && !overlaps(&result, &path) {
            result.push(path);
        }
    }
    result
}

fn recover(chain: &[String]) -> Option<String> {
    let mut parent = "/".to_owned();
    for key in chain {
        parent = directories(&parent)?
            .into_iter()
            .find(|p| folder_id(p) == *key)?;
    }
    Some(parent)
}
#[cfg(windows)]
pub(super) use super::windows::directories;
#[cfg(unix)]
pub(super) fn directories(parent: &str) -> Option<Vec<String>> {
    let (dir, _) = open(Path::new(parent))?;
    let start = std::time::Instant::now();
    let mut found = Vec::new();
    for (i, item) in fs::Dir::read_from(&dir).ok()?.enumerate() {
        if i >= daemon_core::wire::directory::MAX_ENTRIES
            || start.elapsed() > Duration::from_secs(4)
        {
            return None;
        }
        let item = item.ok()?;
        let name = item.file_name();
        let Ok(text) = name.to_str() else {
            continue;
        };
        let path = format!("{}/{text}", parent.trim_end_matches('/'));
        if !allowed(&path) {
            continue;
        }
        let Ok(metadata) = fs::statat(&dir, name, AtFlags::SYMLINK_NOFOLLOW) else {
            continue;
        };
        if FileType::from_raw_mode(metadata.st_mode) == FileType::Directory {
            found.push(path);
        }
    }
    Some(found)
}
fn children(parent: &str, offset: usize) -> Option<Page> {
    let mut found = directories(parent)?;
    found.sort_unstable();
    found.dedup();
    Some(Page {
        parent: parent.to_owned(),
        more: found.len() > offset + PAGE,
        children: found.into_iter().skip(offset).take(PAGE).collect(),
    })
}

fn list(home: &Path, request: &Request, policy: &FolderPolicy) -> Option<Page> {
    if !request.valid() {
        return None;
    }
    let mut index = paths(home)?;
    let parent = match &request.parent {
        Some(id) => index.iter().find(|path| folder_id(path) == *id)?.as_str(),
        None => "/",
    };
    let page = children(parent, request.offset)?;
    index.retain(|p| !page.children.contains(p) && p != &page.parent);
    if page.parent != "/" {
        index.push(page.parent.clone());
    }
    index.extend(page.children.iter().cloned());
    if index.len() > CAP {
        let mut remove = index.len() - CAP;
        index.retain(|p| {
            if remove == 0 || policy.selected.is_some() && policy.enabled(p) {
                return true;
            }
            remove -= 1;
            false
        });
    }
    private_file::write(home, INDEX, &serde_json::to_vec(&index).ok()?).ok()?;
    Some(page)
}

pub(in crate::runtime) async fn run(
    home: PathBuf,
    target: HubTarget,
    mut asks: watch::Receiver<Option<Request>>,
    policies: watch::Receiver<Option<FolderPolicy>>,
) {
    while asks.changed().await.is_ok() {
        let Some(request) = asks.borrow_and_update().clone() else {
            continue;
        };
        let Some(auth) = target.credential().await else {
            continue;
        };
        let mut next = Some(request);
        let mut idle = 0;
        while idle < 30 {
            let message = if let Some(request) = next.take() {
                let path = home.clone();
                let policy = policies.borrow().clone().unwrap_or_default();
                let ticket = request.ticket;
                let page = tokio::task::spawn_blocking(move || list(&path, &request, &policy))
                    .await
                    .ok()
                    .flatten();
                idle = 0;
                Message::Reply { ticket, page }
            } else {
                idle += 1;
                tokio::time::sleep(Duration::from_secs(1)).await;
                Message::Poll
            };
            let body = Exchange {
                device: target.device,
                storage_directory: message,
            };
            let Answer::Accepted(response) = target.hub.directory(&auth.token, &body).await else {
                break;
            };
            next = response.browse_folders;
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    #[test]
    fn workspace_browse_issues_only_local_directories_and_restores_custom_selections() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().canonicalize().unwrap();
        let folder = home.join("parent");
        std::fs::create_dir(&folder).unwrap();
        let parent = folder.to_str().unwrap().to_owned();
        let child = folder.join("my builds");
        std::fs::create_dir(&child).unwrap();
        std::fs::write(folder.join("file"), "contents").unwrap();
        std::os::unix::fs::symlink("/", folder.join("alias")).unwrap();
        let req = Request {
            ticket: uuid::Uuid::nil(),
            parent: Some(folder_id(&parent)),
            offset: 0,
        };
        assert!(list(&home, &req, &FolderPolicy::default()).is_none());
        private_file::write(&home, INDEX, &serde_json::to_vec(&[&parent]).unwrap()).unwrap();
        let page = list(&home, &req, &FolderPolicy::default()).unwrap();
        assert!(page.matches(&req));
        let path = child.to_str().unwrap();
        assert_eq!(page.children, vec![path]);
        let policy = FolderPolicy {
            recovery: vec![
                path.match_indices('/')
                    .skip(1)
                    .map(|(i, _)| folder_id(&path[..i]))
                    .chain(std::iter::once(folder_id(path)))
                    .collect(),
            ],
            selected: Some(vec![folder_id(path)]),
        };
        let config = home.join("storage-folders.json");
        std::fs::remove_file(home.join(INDEX)).unwrap();
        let report = super::super::sample(&config, &policy).unwrap();
        assert_eq!(report.folders[0].path, path);
        assert_eq!(report.folders[0].bytes, Some(0));
        assert_eq!(include_selected(&home, &policy, vec![parent]), vec![path]);
        std::fs::remove_dir(&child).unwrap();
        std::os::unix::fs::symlink("/", path).unwrap();
        assert!(
            super::super::sample(&config, &policy)
                .unwrap()
                .folders
                .iter()
                .all(|f| f.bytes.is_none())
        );
    }
}
