//! The chosen folders of one job, opened at the source.
use std::os::fd::{AsFd, OwnedFd};

use rustix::io::Errno;

use super::Origin;
use crate::{
    Error, Result,
    engine::{any, folder, walk::Left},
    host::Host,
    path::SourcePath,
    request::Password,
};

/// It keeps the last share open, because the choices of one share usually follow each other.
pub struct Supply<'a> {
    host: &'a dyn Host,
    from: &'a Origin,
    password: Option<&'a Password>,
    open: Option<(String, OwnedFd)>,
    /// A drive was not closed well.
    pub unclean: bool,
}

impl<'a> Supply<'a> {
    pub fn new(host: &'a dyn Host, from: &'a Origin, password: Option<&'a Password>) -> Self {
        Self {
            host,
            from,
            password,
            open: None,
            unclean: false,
        }
    }

    /// # Errors
    /// The source is away or has no such folder.
    pub fn folder(&mut self, path: &SourcePath) -> Result<OwnedFd> {
        let opened = self.look(path.as_str(), |top, inside| folder(top, inside))?;
        opened.map_err(refusal)
    }

    /// As `folder`, for a source that a person saw before: a chosen folder that cannot come is not
    /// the end, but the person must know it.
    ///
    /// # Errors
    /// The source is away.
    pub fn known_folder(
        &mut self,
        path: &SourcePath,
    ) -> Result<std::result::Result<OwnedFd, Left>> {
        let opened = match self.look(path.as_str(), |top, inside| folder(top, inside)) {
            Err(Error::NotFound(_)) => return Ok(Err(Left::NotFound)),
            other => other?,
        };
        Ok(Err(match opened {
            Ok(open) => return Ok(Ok(open)),
            Err(Errno::NOENT | Errno::NOTDIR) => Left::NotFound,
            Err(Errno::LOOP | Errno::XDEV) => Left::Link,
            Err(Errno::ACCESS | Errno::PERM) => Left::NoAccess,
            Err(_) => return Ok(self.again(path.as_str())?.ok_or(Left::Unreadable)),
        }))
    }

    /// Open a file or a folder through a new connection. `None`: the source answers, and the path
    /// cannot be opened.
    pub fn again(&mut self, path: &str) -> Result<Option<OwnedFd>> {
        self.open = None;
        let opened = self.look(path, |top, inside| any(top, inside));
        match opened {
            // The whole share went away.
            Err(Error::NotFound(_)) => Err(Error::SourceGone),
            other => Ok(other?.ok()),
        }
    }

    fn look(
        &mut self,
        path: &str,
        open: impl Fn(std::os::fd::BorrowedFd<'_>, &str) -> rustix::io::Result<OwnedFd>,
    ) -> Result<rustix::io::Result<OwnedFd>> {
        let (share, inside) = match self.from {
            Origin::Drive { .. } => ("", path),
            Origin::Server { .. } => path.split_once('/').unwrap_or((path, "")),
        };
        let inside = if inside.is_empty() { "." } else { inside };
        let top = if let Some(open) = self.open.take().filter(|(name, _)| name == share) {
            open.1
        } else {
            let attached = self.host.attach(self.from, self.password, share)?;
            self.unclean |= attached.unclean;
            attached.top
        };
        let found = open(top.as_fd(), inside);
        self.open = Some((share.to_owned(), top));
        Ok(found)
    }
}

fn refusal(errno: Errno) -> Error {
    match errno {
        Errno::NOENT | Errno::NOTDIR => Error::NotFound("The source has no such folder."),
        Errno::LOOP | Errno::XDEV => Error::BadPath("This is a link and not a folder."),
        Errno::ACCESS | Errno::PERM => Error::SignInRefused,
        _ => Error::SourceGone,
    }
}
