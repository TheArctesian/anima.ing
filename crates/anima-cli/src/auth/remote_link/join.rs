//! How this computer joins a hub, and what it keeps of that.
use super::{RemoteLink, ended};
use crate::{failure::Failure, private_file};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest as _, Sha256};
use std::{fs, io::ErrorKind, path::Path};
use zeroize::Zeroizing;

/// What this computer joins with. A secret, so no `Debug`.
pub(crate) struct Joining<'a> {
    /// `None` when a computer with the name is on the link of the hub already.
    pub(crate) invite: Option<&'a str>,
    /// The hub, when the account site named it. An install code does not name one.
    pub(crate) hub: Option<&'a str>,
    /// Replaces the hub that this computer joined before.
    pub(crate) again: bool,
}

/// The name of the hub that the link joined; absent when an install code did not say it.
const HUB: &str = "hub";
/// There when the link joined a hub: the mark of the invite that it joined with.
const JOINED: &str = "joined";

const NOT_JOINED: &str = "The hub did not let this computer join. The code works once and for ten minutes, and the hub must be on. Make a new command in Anima.";
const ELSEWHERE: &str = "This computer's link belongs to another hub. To move this computer, run: anima daemon install --hosted --move";
const JOINED_BEFORE: &str = "This computer is on the private link already. Use the name that it has there. To add it again, with a new name or after you removed it in Anima, run the same command again with --move, or end the install line with: sh -s -- --again";

impl RemoteLink {
    /// Whether the link joined now, and not before.
    pub(super) async fn join(&self, joining: &Joining<'_>) -> Result<bool, Failure> {
        let (hub, joined) = (self.kept(HUB)?, self.kept(JOINED)?);
        let mark = joining.invite.map(mark);
        let is = |saved: &Option<Zeroizing<Vec<u8>>>, text: Option<&str>| {
            (saved.as_ref().zip(text)).map(|(saved, text)| saved.as_slice() == text.as_bytes())
        };
        // The person runs the same line again after it stopped half way: its invite is spent, and
        // its claim is not.
        if is(&joined, mark.as_deref()) == Some(true) {
            return Ok(false);
        }
        let elsewhere = is(&hub, joining.hub) == Some(false);
        if elsewhere && !joining.again {
            return Err(ended(ELSEWHERE));
        }
        let (Some(invite), Some(mark)) = (joining.invite, mark) else {
            if elsewhere || joined.is_none() {
                return Err(ended(name_taken(joining.hub.is_some())));
            }
            // Nothing here proves that the link joined this hub, so its name is not kept.
            return Ok(false);
        };
        if joined.is_some() && !joining.again {
            return Err(ended(JOINED_BEFORE));
        }
        self.join_with_a_new_key(invite)
            .await
            .map_err(|error| match joining.hub {
                Some(_) => error,
                None => ended(NOT_JOINED),
            })?;
        self.use_the_new_key().await?;
        if let Some(hub) = joining.hub {
            self.keep(HUB, hub.as_bytes())?;
        }
        self.keep(JOINED, mark.as_bytes())?;
        Ok(true)
    }

    /// A hub never permits a key again that has left its list (LNK-004), so each join makes one. It
    /// does so in a folder of its own: a refused join leaves the link that runs as it is.
    async fn join_with_a_new_key(&self, invite: &str) -> Result<(), Failure> {
        let next = self.dir.join("state.new");
        remove_folder(&next)?;
        let next = (next.to_str()).ok_or_else(|| ended("The link path is not text."))?;
        self.command(&["join", "-state", next], Some(invite))
            .await
            .map(drop)
    }

    /// The link that runs could write its old key into the new folder, so it stops first.
    async fn use_the_new_key(&self) -> Result<(), Failure> {
        if self.installed {
            self.command(&["unit", "remove"], None).await?;
        }
        self.forget(HUB)?;
        self.forget(JOINED)?;
        let [state, next, old] =
            ["state", "state.new", "state.old"].map(|name| self.dir.join(name));
        remove_folder(&old)?;
        match fs::rename(&state, &old) {
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(not_written()),
            _ => {}
        }
        fs::rename(&next, &state).map_err(|_| not_written())?;
        // A link that is still stopping can hold this folder; the next join removes it.
        let _ = fs::remove_dir_all(&old);
        Ok(())
    }

    fn kept(&self, name: &str) -> Result<Option<Zeroizing<Vec<u8>>>, Failure> {
        private_file::read(&self.dir.join(name))
            .map_err(|_| ended("The link's saved account could not be read."))
    }

    pub(super) fn keep(&self, name: &str, text: &[u8]) -> Result<(), Failure> {
        private_file::write(&self.dir, name, text).map_err(|_| not_written())
    }

    fn forget(&self, name: &str) -> Result<(), Failure> {
        match fs::remove_file(self.dir.join(name)) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(not_written()),
            _ => Ok(()),
        }
    }
}

/// Tells one invite from another without keeping the secret.
fn mark(invite: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(invite.as_bytes()))
}

const fn name_taken(can_choose: bool) -> &'static str {
    if can_choose {
        "Another computer of your hub has this name already. Run the same command again with a name of its own: add --computer NAME, or end the install line with: sh -s -- --computer NAME"
    } else {
        "Another computer of your hub has the name of this code already. Make a new command in Anima with a different name."
    }
}

fn remove_folder(folder: &Path) -> Result<(), Failure> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(not_written()),
        _ => Ok(()),
    }
}

fn not_written() -> Failure {
    ended("The private link directory could not be written.")
}
