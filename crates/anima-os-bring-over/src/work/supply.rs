//! The chosen folders of one job, opened at the source.
use std::os::fd::{AsFd as _, OwnedFd};

use rustix::io::Errno;

use super::Origin;
use crate::{
    Error, Result,
    engine::{again::Opened, any, folder, walk::Left},
    host::{Attached, Host},
    path::SourcePath,
    request::Password,
};

/// It keeps the last share open, because the choices of one share usually follow each other.
pub struct Supply<'a> {
    host: &'a dyn Host,
    from: &'a Origin,
    password: Option<&'a Password>,
    open: Option<(String, Attached)>,
    /// A drive was not closed well.
    pub unclean: bool,
    /// As in `Attached`, for what was open last.
    pub true_times: bool,
}

impl<'a> Supply<'a> {
    pub fn new(host: &'a dyn Host, from: &'a Origin, password: Option<&'a Password>) -> Self {
        Self {
            host,
            from,
            password,
            open: None,
            unclean: false,
            true_times: false,
        }
    }

    /// # Errors
    /// The source is away or has no such folder.
    pub fn folder(&mut self, path: &SourcePath) -> Result<OwnedFd> {
        let opened = self.look(path.as_str(), |top, inside| folder(top, inside))?;
        opened.map_err(|errno| match refusal(errno) {
            // The drive can have the folder where only its own computer finds it.
            Error::NotFound(_) if self.unclean => Error::NotClosedWell,
            error => error,
        })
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
            Err(_) => {
                return Ok(match self.again(path.as_str())? {
                    Opened::Open(open) => Ok(open),
                    Opened::Refused | Opened::Bad => Err(Left::Unreadable),
                });
            }
        }))
    }

    /// `folder` at the first look at the source, and later `known_folder`.
    ///
    /// # Errors
    /// As those two.
    pub fn chosen(
        &mut self,
        path: &SourcePath,
        first: bool,
    ) -> Result<std::result::Result<OwnedFd, Left>> {
        if first {
            self.folder(path).map(Ok)
        } else {
            self.known_folder(path)
        }
    }

    /// Open a file or a folder that could not be read. A server gets a new connection. A drive must
    /// give bytes, or the pass ends and the next one opens the drive again: a format can refuse to
    /// be open twice, and the walk still has the first one.
    ///
    /// # Errors
    /// The source is away.
    pub fn again(&mut self, path: &str) -> Result<Opened> {
        let device = self.open.as_ref().and_then(|open| open.1.device.as_deref());
        let is_drive = device.is_some();
        match device {
            Some(device) if !self.host.answers(device) => return Err(Error::SourceGone),
            Some(_) => {}
            None => self.open = None,
        }
        match self.look(path, |top, inside| any(top, inside)) {
            Ok(Ok(open)) => Ok(Opened::Open(open)),
            Ok(Err(errno)) if is_about_the_name(errno) => Ok(Opened::Refused),
            Ok(Err(_)) if is_drive => Ok(Opened::Bad),
            // The whole share went away, or the way to it.
            Ok(Err(_)) | Err(Error::NotFound(_)) => Err(Error::SourceGone),
            Err(error) => Err(error),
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
        let attached = if let Some(open) = self.open.take().filter(|(name, _)| name == share) {
            open.1
        } else {
            self.host.attach(self.from, self.password, share)?
        };
        self.unclean |= attached.unclean;
        self.true_times = attached.true_times;
        let found = open(attached.top.as_fd(), inside);
        self.open = Some((share.to_owned(), attached));
        Ok(found)
    }
}

/// The source answers, and only this name is the trouble.
const fn is_about_the_name(errno: Errno) -> bool {
    matches!(
        errno,
        Errno::NOENT
            | Errno::NOTDIR
            | Errno::ISDIR
            | Errno::LOOP
            | Errno::XDEV
            | Errno::ACCESS
            | Errno::PERM
            | Errno::NAMETOOLONG
            | Errno::INVAL
            | Errno::ILSEQ
            | Errno::OPNOTSUPP
            | Errno::BUSY
            | Errno::TXTBSY
    )
}

fn refusal(errno: Errno) -> Error {
    match errno {
        Errno::NOENT | Errno::NOTDIR => Error::NotFound("The source has no such folder."),
        Errno::LOOP | Errno::XDEV => Error::BadPath("This is a link and not a folder."),
        Errno::ACCESS | Errno::PERM => Error::SignInRefused,
        _ => Error::SourceGone,
    }
}
