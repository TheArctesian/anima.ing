//! The keys that open the copies at one place. restic names each key with a user, which tells the
//! recovery key of the person from the key of a server.
use std::{ffi::OsString, path::Path};

use serde::Deserialize;

use super::{Repository, Request, UNEXPECTED, done, server_name};
use crate::failure::{Failure, Reason};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyOf {
    Person,
    Server,
}

impl KeyOf {
    const fn user(self) -> &'static str {
        match self {
            Self::Person => "recovery",
            Self::Server => "server",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Key {
    pub id: String,
    /// The key that opened the copies for this answer.
    pub current: bool,
    #[serde(rename = "userName")]
    user: String,
}

impl Key {
    #[must_use]
    pub fn is_of(&self, owner: KeyOf) -> bool {
        self.user == owner.user()
    }
}

impl Repository<'_> {
    /// # Errors
    /// The place is away, or its key file does not open the copies.
    pub fn keys(&self) -> Result<Vec<Key>, Failure> {
        self.ready()?;
        let mut found = None;
        let request = Request::read(vec!["key".into(), "list".into()]);
        let ended = self.run(request, &mut |line| {
            found = serde_json::from_slice(line).ok().or(found.take());
        })?;
        done(&ended, Reason::TargetAway)?;
        found.ok_or(UNEXPECTED)
    }

    /// Lets the key in the private file `key` open the copies too.
    ///
    /// # Errors
    /// The place is away or read-only, or restic fails.
    pub fn add_key(&self, key: &Path, (owner, server): (KeyOf, &str)) -> Result<(), Failure> {
        self.writable()?;
        self.ready()?;
        let mut arguments: Vec<OsString> = ["key", "add", "--user", owner.user(), "--host"]
            .map(OsString::from)
            .into();
        arguments.push(server_name(server)?.into());
        arguments.push("--new-password-file".into());
        arguments.push(key.into());
        self.alone(|| {
            let ended = self.run(Request::short(arguments.clone()), &mut |_| ())?;
            done(&ended, Reason::TargetAway)
        })
    }

    /// # Errors
    /// The place is away or read-only, or it is the key that opens the copies now.
    pub fn remove_key(&self, key: &Key) -> Result<(), Failure> {
        self.writable()?;
        self.ready()?;
        if key.current || !key.id.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(Failure::refused("This key cannot be removed."));
        }
        self.alone(|| {
            let arguments = vec!["key".into(), "remove".into(), key.id.clone().into()];
            let ended = self.run(Request::short(arguments), &mut |_| ())?;
            done(&ended, Reason::TargetAway)
        })
    }
}
