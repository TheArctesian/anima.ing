//! The chosen folders of one job, opened at the source.
use std::os::fd::OwnedFd;

use rustix::io::Errno;

use super::Origin;
use crate::{Error, Result, engine::folder, host::Host, path::SourcePath, request::Password};

/// It keeps the last share open, because the choices of one share usually follow each other.
pub struct Supply<'a> {
    host: &'a dyn Host,
    from: &'a Origin,
    password: Option<&'a Password>,
    open: Option<(String, OwnedFd)>,
}

impl<'a> Supply<'a> {
    pub fn new(host: &'a dyn Host, from: &'a Origin, password: Option<&'a Password>) -> Self {
        Self {
            host,
            from,
            password,
            open: None,
        }
    }

    /// # Errors
    /// The source is away or has no such folder.
    pub fn folder(&mut self, path: &SourcePath) -> Result<OwnedFd> {
        let (share, inside) = match self.from {
            Origin::Drive { .. } if path.is_whole() => ("", "."),
            Origin::Drive { .. } => ("", path.as_str()),
            Origin::Server { .. } => path.split(),
        };
        let open = if let Some(open) = self.open.take().filter(|(name, _)| name == share) {
            open
        } else {
            let top = self.host.attach(self.from, self.password, share)?;
            (share.to_owned(), top)
        };
        let found = folder(&open.1, inside).map_err(refusal);
        self.open = Some(open);
        found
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
