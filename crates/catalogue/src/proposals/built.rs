//! A higher number is not always a newer image: LinuxServer.io starts its build numbers again
//! (`-ls329` was built before `-ls1`), and a project can publish an old release again. So a tag is
//! proposed only when its image was not built before the pinned image. Of tags with the same
//! numbers (they differ only by a commit name), the one built last is proposed.

use chrono::{DateTime, Utc};

use super::{Registry, choice::Skip};

/// How many tags the guard reads before it gives up.
const TRIES: usize = 8;

/// The image of an entry as it is pinned now.
#[derive(Clone, Copy)]
pub(super) struct Pinned<'a> {
    pub(super) repository: &'a str,
    /// `sha256:` and 64 hexadecimal digits.
    pub(super) digest: &'a str,
}

/// What the guard has read so far.
struct Reads<'a, R> {
    registry: &'a mut R,
    pinned: Pinned<'a>,
    pinned_at: Option<DateTime<Utc>>,
    count: usize,
}

impl<R: Registry> Reads<'_, R> {
    /// The place in `tags` of the tag built last of those not built before the pinned image.
    /// A tag or a pinned image that gives no time is not older; none is older than a time.
    fn latest(&mut self, tags: &[String]) -> Result<Option<usize>, Skip> {
        let mut latest: Option<(usize, Option<DateTime<Utc>>)> = None;
        for (at, tag) in tags.iter().enumerate() {
            self.count += 1;
            if self.count > TRIES {
                break;
            }
            let built =
                (self.registry.built(self.pinned.repository, tag)).map_err(Skip::Registry)?;
            let older =
                (self.pinned_at).is_some_and(|pinned| built.is_some_and(|built| built < pinned));
            if !older && latest.is_none_or(|(_, last)| built > last) {
                latest = Some((at, built));
            }
        }
        Ok(latest.map(|(at, _)| at))
    }
}

/// The group and the place in it of the tag to propose. `groups` holds the newer tags, highest
/// number first, each group with the tags of the same numbers. One tag of the highest group is
/// read only when the pinned image gives a time.
///
/// # Errors
/// [`Skip::Older`] when each tag that the guard reads is older than the pinned image;
/// [`Skip::Registry`] when the registry was not read.
pub(super) fn not_older(
    registry: &mut impl Registry,
    pinned: Pinned<'_>,
    groups: &[Vec<String>],
) -> Result<(usize, usize), Skip> {
    let pinned_at = (registry.built(pinned.repository, pinned.digest)).map_err(Skip::Registry)?;
    let mut reads = Reads {
        registry,
        pinned,
        pinned_at,
        count: 0,
    };
    for (group, tags) in groups.iter().enumerate() {
        if pinned_at.is_none() && tags.len() == 1 {
            return Ok((group, 0));
        }
        if let Some(at) = reads.latest(tags)? {
            return Ok((group, at));
        }
        if reads.count >= TRIES {
            break;
        }
    }
    let first = groups.first().and_then(|tags| tags.first());
    Err(Skip::Older {
        tag: first.cloned().unwrap_or_default(),
    })
}
