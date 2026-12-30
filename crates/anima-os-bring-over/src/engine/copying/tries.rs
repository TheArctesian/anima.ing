//! How often one file is tried, and what becomes of one that cannot be copied.
use rustix::fs::fstat;

use super::Copying;
use crate::{
    Error, Result,
    engine::{
        again::Again,
        walk::{Found, Left},
    },
};

/// How often a file that changes, or that the drive gives back wrong, is copied again.
const TRIES: u32 = 3;
/// After so many failed reads, a new connection shows whether the source is still there.
const UNREAD: u32 = 2;

/// Why one try to copy a file did not work.
#[derive(Clone, Copy)]
pub(super) enum Miss {
    /// The source gave an error.
    Unread,
    /// It was not the same file at the end.
    Changed,
    /// The drive of this server gave back other bytes.
    BadChecksum,
    Stop(Error),
}

impl From<Error> for Miss {
    fn from(error: Error) -> Self {
        Self::Stop(error)
    }
}

impl Copying<'_> {
    /// Copy a file into `part`, or say why it stays at the source.
    pub(super) fn fetch(
        &mut self,
        found: &mut Found<'_>,
        again: &mut Again<'_>,
    ) -> Result<Option<Left>> {
        if again.is_bad(found.path) {
            return Ok(Some(Left::Unreadable));
        }
        let (mut unread, mut others) = (0, 0);
        loop {
            let copied = self.copy(&mut found.file, &found.stat, again.reading);
            match copied {
                Ok(()) if unread < UNREAD => again.worked(),
                Ok(()) => again.rescued()?,
                Err(Miss::Stop(error)) => return Err(error),
                Err(Miss::Unread) => unread += 1,
                Err(_) => others += 1,
            }
            match copied {
                Ok(()) => return Ok(None),
                Err(Miss::BadChecksum) if others == TRIES => return Err(Error::BadChecksum),
                Err(_) if others == TRIES => return Ok(Some(Left::Changing)),
                Err(_) if unread > UNREAD => {
                    again.give_up(found.path);
                    return Ok(Some(Left::Unreadable));
                }
                Err(Miss::Unread) if unread == UNREAD => {
                    if let Some(why) = connect(found, again)? {
                        return Ok(Some(why));
                    }
                }
                Err(_) => {}
            }
            // The file as it is before the next try. When this fails, the try fails too.
            if let Ok(stat) = fstat(&found.file) {
                found.stat = stat;
            }
        }
    }
}

/// Open the file through a new connection, or say why it stays at the source.
fn connect(found: &mut Found<'_>, again: &mut Again<'_>) -> Result<Option<Left>> {
    let Some(open) = again.reopen(found.path)? else {
        return Ok(Some(Left::Unreadable));
    };
    found.file = open.into();
    let is_file = found.file.metadata().is_ok_and(|now| now.is_file());
    Ok((!is_file).then_some(Left::Changing))
}
