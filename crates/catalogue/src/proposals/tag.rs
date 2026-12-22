//! The scheme of a version in a tag: its numbers, and the text between them (HOST-067).
//! Two versions are in the same scheme when only their numbers differ: `1.2.3` and `1.10.0`,
//! `7.0.3.10918-ls328` and `7.0.4.11002-ls330`; never `1.2.3` and `1.3.0-rc1`.

use std::cmp::Ordering;

const SEPARATORS: [char; 3] = ['.', '-', '_'];
/// The shortest commit name that a tag gives, as in `2026.12.19-d32e8c0b9`.
const SHORTEST_COMMIT: usize = 7;
/// The words of a tag that is a pre-release or that moves.
const NOT_STABLE: [&str; 18] = [
    "alpha",
    "beta",
    "rc",
    "pre",
    "preview",
    "dev",
    "develop",
    "nightly",
    "canary",
    "snapshot",
    "test",
    "next",
    "edge",
    "unstable",
    "experimental",
    "latest",
    "main",
    "master",
];

#[derive(Clone, Debug, PartialEq, Eq)]
enum Part {
    Number(u64),
    /// A commit name, which differs between builds and is not compared.
    Commit,
    Text(String),
}

/// A version read as its parts: `v1.2.3-cuda` is `v`, 1, `.`, 2, `.`, 3, `-` and `cuda`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Scheme {
    parts: Vec<Part>,
}

fn is_commit(segment: &str) -> bool {
    segment.len() >= SHORTEST_COMMIT
        && segment
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        && segment.bytes().any(|byte| byte.is_ascii_digit())
        && segment.bytes().any(|byte| byte.is_ascii_lowercase())
}

/// The runs of digits and of other characters of one segment; `None` for a number too large.
fn runs(segment: &str, parts: &mut Vec<Part>) -> Option<()> {
    let mut rest = segment;
    while let Some(first) = rest.chars().next() {
        let digits = first.is_ascii_digit();
        let end = rest
            .find(|next: char| next.is_ascii_digit() != digits)
            .unwrap_or(rest.len());
        let (run, after) = rest.split_at(end);
        parts.push(if digits {
            Part::Number(run.parse().ok()?)
        } else {
            Part::Text(run.to_owned())
        });
        rest = after;
    }
    Some(())
}

impl Scheme {
    /// The parts of `version`; `None` when a number does not fit in 64 bits.
    pub(super) fn read(version: &str) -> Option<Self> {
        let mut parts = Vec::new();
        for segment in version.split_inclusive(SEPARATORS) {
            let (body, separator) = match segment.strip_suffix(SEPARATORS) {
                Some(body) => (body, &segment[body.len()..]),
                None => (segment, ""),
            };
            if is_commit(body) {
                parts.push(Part::Commit);
            } else {
                runs(body, &mut parts)?;
            }
            if !separator.is_empty() {
                parts.push(Part::Text(separator.to_owned()));
            }
        }
        Some(Self { parts })
    }

    fn numbers(&self) -> impl Iterator<Item = u64> + '_ {
        self.parts.iter().filter_map(|part| match part {
            Part::Number(number) => Some(*number),
            Part::Commit | Part::Text(_) => None,
        })
    }

    /// A tag with no number, such as `latest` or `stable`, moves to each new build.
    pub(super) fn moves(&self) -> bool {
        self.numbers().next().is_none()
    }

    /// The version names a pre-release or a branch: `rc`, `beta`, `nightly`, `main`.
    pub(super) fn pre_release(&self) -> bool {
        self.parts.iter().any(|part| match part {
            Part::Text(text) => NOT_STABLE.contains(&text.to_ascii_lowercase().as_str()),
            Part::Number(_) | Part::Commit => false,
        })
    }

    /// The same text between the numbers, in the same places.
    pub(super) fn same_as(&self, other: &Self) -> bool {
        self.parts.len() == other.parts.len()
            && (self.parts.iter().zip(&other.parts)).all(|pair| match pair {
                (Part::Number(_), Part::Number(_)) | (Part::Commit, Part::Commit) => true,
                (Part::Text(left), Part::Text(right)) => left == right,
                _ => false,
            })
    }

    /// The order of two versions of the same scheme, by their numbers from the left.
    pub(super) fn order(&self, other: &Self) -> Ordering {
        self.numbers().cmp(other.numbers())
    }

    /// The numbers up to the first that is not 0, as a range of Cargo starting with `^` reads
    /// them: `4.0.0` is 4, `0.40.25` is 0.40, and a change of them is a major change.
    pub(super) fn major(&self) -> Vec<u64> {
        let mut major = Vec::new();
        for number in self.numbers() {
            major.push(number);
            if number != 0 {
                break;
            }
        }
        major
    }
}
