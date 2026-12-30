//! A look into a source, before any job. It saves nothing.
use std::os::fd::OwnedFd;

use rustix::fs::{AtFlags, Dir, FileType, statat};
use serde::Serialize;

use super::{Origin, desk::origin, supply::Supply};
use crate::{
    Error, Result, address,
    host::Host,
    path::{SourcePath, works},
    request::{Browse, Source},
    server::{Login, negotiate},
};

const PAGE: usize = 500;
const NAMES: usize = 100_000;

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Page {
    pub entries: Vec<Entry>,
    pub next: Option<String>,
    /// The folders whose name is not a text that can be shown or used.
    pub unreadable: usize,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub name: String,
    pub kind: &'static str,
    /// The size of a folder is known only after a check.
    pub bytes: Option<u64>,
}

/// Which file services the server at `typed` has.
///
/// # Errors
/// The address is not in the own network, nothing answers, or the server is too old.
pub fn probe(host: &dyn Host, typed: &str) -> Result<Vec<&'static str>> {
    let address = address::pin(typed, |name| host.resolve(name))?;
    negotiate::require_version_3(address)?;
    Ok(vec!["smb"])
}

/// The folders inside one folder of a source, or the shares of a server.
///
/// # Errors
/// The source is away, refuses the sign-in, or has no such folder.
pub fn browse(host: &dyn Host, request: &Browse) -> Result<Page> {
    let from = origin(host, &request.source)?;
    let password = match &request.source {
        Source::Drive { .. } => None,
        Source::Server { password, .. } => password.as_ref(),
    };
    let after = request.after.as_deref();
    if let (Origin::Server { address, user, .. }, "") = (&from, &*request.path) {
        let login = Login {
            address: *address,
            name: user.as_deref(),
            password,
        };
        return Ok(page((host.shares(login)?, 0), after));
    }
    let mut supply = Supply::new(host, &from, password);
    let open = if request.path.is_empty() {
        supply.folder(&SourcePath::whole())?
    } else {
        supply.folder(&SourcePath::try_from(request.path.clone())?)?
    };
    Ok(page(folders(open)?, after))
}

/// The names that can be shown, sorted, and the number of the others.
fn folders(open: OwnedFd) -> Result<(Vec<String>, usize)> {
    let mut entries = Dir::new(open).map_err(Error::at_source)?;
    let (mut names, mut unreadable) = (Vec::new(), 0);
    while let Some(entry) = entries.next() {
        let entry = entry.map_err(Error::at_source)?;
        if [c".", c".."].contains(&entry.file_name()) {
            continue;
        }
        let kind = match entry.file_type() {
            // Some formats do not say it in the list.
            FileType::Unknown => {
                let here = entries.fd().map_err(Error::at_source)?;
                let stat = statat(here, entry.file_name(), AtFlags::SYMLINK_NOFOLLOW);
                stat.map_or(FileType::Unknown, |stat| {
                    FileType::from_raw_mode(stat.st_mode)
                })
            }
            kind => kind,
        };
        if kind != FileType::Directory {
            continue;
        }
        match entry.file_name().to_str() {
            Ok(name) if works(name) => names.push(name.to_owned()),
            _ => unreadable += 1,
        }
        if names.len() + unreadable > NAMES {
            return Err(Error::TooMany("This folder has too many folders to show."));
        }
    }
    names.sort();
    Ok((names, unreadable))
}

fn page((sorted, unreadable): (Vec<String>, usize), after: Option<&str>) -> Page {
    let mut rest = sorted
        .into_iter()
        .skip_while(|name| after.is_some_and(|after| name.as_str() <= after))
        .peekable();
    let names: Vec<_> = rest.by_ref().take(PAGE).collect();
    Page {
        next: rest.peek().and(names.last().cloned()),
        unreadable,
        entries: names
            .into_iter()
            .map(|name| Entry {
                name,
                kind: "folder",
                bytes: None,
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_list_comes_in_pages_with_each_name_once() {
        let all: Vec<_> = (0..1200).map(|number| format!("{number:04}")).collect();
        let (mut seen, mut after) = (Vec::new(), None);
        loop {
            let found = page((all.clone(), 0), after.as_deref());
            seen.extend(found.entries.into_iter().map(|entry| entry.name));
            after = found.next;
            if after.is_none() {
                break;
            }
        }
        assert_eq!(seen, all);
        assert_eq!(page((all[..500].to_vec(), 0), None).next, None);
    }
}
