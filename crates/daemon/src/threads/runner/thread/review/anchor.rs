//! Git hunk coordinates used to derive and relocate exact comment anchors.

use agent_threads::git::workspace::Side;
use serde::{Deserialize, Serialize};

const CONTEXT: usize = 3;
const MOST_EXCERPT_BYTES: usize = 1_024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Anchor {
    digest: [u8; 32],
    pub side: Side,
    pub line: u32,
    pub excerpt: Vec<String>,
    focus: usize,
}

impl Anchor {
    pub(super) fn at(patch: &str, digest: [u8; 32], side: Side, line: u32) -> Option<Self> {
        let hunks = hunks_on(patch, side)?;
        let mut candidates = hunks.iter().filter_map(|hunk| {
            let index = hunk.iter().position(|row| row.line == line)?;
            let start = index.saturating_sub(CONTEXT);
            let end = (index + CONTEXT + 1).min(hunk.len());
            let excerpt = &hunk[start..end];
            let bytes = excerpt.iter().map(|row| row.text.len()).sum::<usize>();
            (bytes <= MOST_EXCERPT_BYTES).then(|| Self {
                digest,
                line,
                side,
                focus: index - start,
                excerpt: excerpt.iter().map(|row| row.text.to_owned()).collect(),
            })
        });
        let anchor = candidates.next()?;
        candidates.next().is_none().then_some(anchor)
    }

    pub(super) fn locate(&self, patch: &str, digest: [u8; 32]) -> Option<u32> {
        if self.digest == digest {
            return Some(self.line);
        }
        if self.excerpt.is_empty() || self.focus >= self.excerpt.len() {
            return None;
        }
        let hunks = hunks_on(patch, self.side)?;
        let mut matches = hunks.iter().flat_map(|hunk| {
            hunk.windows(self.excerpt.len())
                .filter(|window| {
                    window
                        .iter()
                        .zip(&self.excerpt)
                        .all(|(item, text)| item.text == text)
                })
                .map(|window| window[self.focus].line)
        });
        let line = matches.next()?;
        matches.next().is_none().then_some(line)
    }
}

#[derive(Clone, Copy)]
struct Row<'a> {
    line: u32,
    text: &'a str,
}

fn hunks_on(patch: &str, side: Side) -> Option<Vec<Vec<Row<'_>>>> {
    let mut hunks = Vec::new();
    let mut reading: Option<Hunk<'_>> = None;
    for raw in patch.split_terminator('\n') {
        if raw.starts_with("diff --git ") || raw.starts_with("@@ ") {
            if let Some(done) = reading.take() {
                hunks.push(done.finish()?);
            }
            if raw.starts_with("@@ ") {
                reading = Some(Hunk::header(raw)?);
            }
        } else if let Some(hunk) = reading.as_mut() {
            hunk.push(raw, side)?;
        }
    }
    if let Some(done) = reading {
        hunks.push(done.finish()?);
    }
    Some(hunks)
}

struct Hunk<'a> {
    old: Range,
    new: Range,
    rows: Vec<Row<'a>>,
}

impl<'a> Hunk<'a> {
    fn header(header: &str) -> Option<Self> {
        let mut fields = header.strip_prefix("@@ ")?.split_ascii_whitespace();
        let old = Range::of(fields.next()?.strip_prefix('-')?)?;
        let new = Range::of(fields.next()?.strip_prefix('+')?)?;
        (fields.next()? == "@@").then(|| Self {
            old,
            new,
            rows: Vec::new(),
        })
    }

    fn push(&mut self, raw: &'a str, side: Side) -> Option<()> {
        let (mark, text) = raw.split_at_checked(1)?;
        let (old, new) = match mark {
            " " => (Some(self.old.next()?), Some(self.new.next()?)),
            "-" => (Some(self.old.next()?), None),
            "+" => (None, Some(self.new.next()?)),
            "\\" => return Some(()),
            _ => return None,
        };
        if let Some(line) = if side == Side::Old { old } else { new } {
            self.rows.push(Row { line, text });
        }
        Some(())
    }

    fn finish(self) -> Option<Vec<Row<'a>>> {
        (self.old.remaining == 0 && self.new.remaining == 0).then_some(self.rows)
    }
}

struct Range {
    line: u32,
    remaining: u32,
}

impl Range {
    fn of(text: &str) -> Option<Self> {
        let (start, count) = text.split_once(',').unwrap_or((text, "1"));
        Some(Self {
            line: start.parse().ok()?,
            remaining: count.parse().ok()?,
        })
    }

    fn next(&mut self) -> Option<u32> {
        self.remaining = self.remaining.checked_sub(1)?;
        let line = self.line;
        self.line = self.line.checked_add(1)?;
        (line > 0).then_some(line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn th43_relocates_only_one_exact_same_side_excerpt() {
        let first = "@@ -0,0 +1,3 @@\n+before\n+look here\n+after\n";
        assert!(Anchor::at(first, [1; 32], Side::Old, 2).is_none());
        let anchor = Anchor::at(first, [1; 32], Side::New, 2).expect("selected added line");
        let moved = "@@ -0,0 +5,3 @@\n+before\n+look here\n+after\n";
        assert_eq!(anchor.locate(moved, [2; 32]), Some(6));
        let repeated = format!("{moved}@@ -0,0 +12,3 @@\n+before\n+look here\n+after\n");
        assert_eq!(anchor.locate(&repeated, [3; 32]), None);
    }
}
