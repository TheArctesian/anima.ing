use std::collections::VecDeque;

use daemon_core::wire::container_follow::{Chunk, Line};
use zeroize::Zeroizing;

const RING_ENTRIES: usize = 1_000;
const RING_BYTES: usize = 256 * 1024;
const PAGE_ENTRIES: usize = 200;
const PAGE_BYTES: usize = 64 * 1024;

pub(super) struct Ring {
    items: VecDeque<LogMark>,
    bytes: usize,
    next: u64,
    next_source: u64,
    last: Option<(u64, [u8; 32])>,
}

enum LogMark {
    Line { text: Zeroizing<String>, cut: bool },
    SourceGap,
}

pub(in crate::work::jobs) struct Entry {
    pub(in crate::work::jobs) sequence: u64,
    pub(in crate::work::jobs) text: Zeroizing<String>,
    pub(in crate::work::jobs) cut: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::work::jobs) enum Gap {
    Retention(u64),
    SourceDropped(u64),
}

pub(in crate::work::jobs) struct Page {
    pub(in crate::work::jobs) entries: Vec<Entry>,
    pub(in crate::work::jobs) gap: Option<Gap>,
    pub(super) next: u64,
}

impl Default for Ring {
    fn default() -> Self {
        Self {
            items: VecDeque::new(),
            bytes: 0,
            next: 1,
            next_source: 1,
            last: None,
        }
    }
}

impl Ring {
    pub(super) fn ingest(&mut self, chunk: Chunk, identity: [u8; 32]) -> Option<u64> {
        if !chunk.valid() {
            return None;
        }
        let first = chunk.first_sequence;
        if first < self.next_source {
            return (self.last == Some((first, identity))).then_some(self.next_source);
        }
        if first != self.next_source {
            return None;
        }
        if let Some(entries) = chunk.entries {
            if entries.is_empty() {
                return Some(self.next_source);
            }
            self.next_source += entries.len() as u64;
            for line in entries {
                self.append(LogMark::line(line));
            }
        } else if let Some(gap) = chunk.source_gap {
            self.next_source = gap.next_sequence;
            self.append(LogMark::SourceGap);
        }
        self.last = Some((first, identity));
        Some(self.next_source)
    }

    fn append(&mut self, item: LogMark) {
        self.bytes += item.bytes();
        self.items.push_back(item);
        self.next += 1;
        while self.items.len() > RING_ENTRIES || self.bytes > RING_BYTES {
            let removed = self.items.pop_front().expect("the ring is over its bound");
            self.bytes -= removed.bytes();
        }
    }

    pub(super) fn page(&self, expected: u64) -> Option<Page> {
        if expected == 0 || expected > self.next {
            return None;
        }
        let oldest = self.next - self.items.len() as u64;
        let mut page = Page {
            entries: Vec::new(),
            gap: (expected < oldest).then_some(Gap::Retention(oldest)),
            next: expected.max(oldest),
        };
        let mut bytes = 0;
        for item in self
            .items
            .iter()
            .skip(usize::try_from(page.next - oldest).ok()?)
        {
            match item {
                LogMark::Line { text, cut } => {
                    if page.entries.len() == PAGE_ENTRIES || bytes + item.bytes() > PAGE_BYTES {
                        break;
                    }
                    page.entries.push(Entry {
                        sequence: page.next,
                        text: text.clone(),
                        cut: *cut,
                    });
                    bytes += item.bytes();
                }
                LogMark::SourceGap => {
                    if page.gap.is_some() || !page.entries.is_empty() {
                        break;
                    }
                    page.gap = Some(Gap::SourceDropped(page.next + 1));
                }
            }
            page.next += 1;
        }
        Some(page)
    }
}

impl LogMark {
    fn line(line: Line) -> Self {
        let mut text = Zeroizing::new(line.text);
        text.retain(|ch| !crate::text::is_invisible(ch));
        Self::Line {
            text,
            cut: line.cut,
        }
    }

    fn bytes(&self) -> usize {
        match self {
            Self::Line { text, .. } => text.len() + 1,
            Self::SourceGap => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use daemon_core::wire::container_follow::{MAX_LINES, SourceGap};

    use super::*;

    fn entries(first_sequence: u64, count: usize, text: &str) -> Chunk {
        Chunk {
            first_sequence,
            entries: Some(vec![
                Line {
                    text: text.to_owned(),
                    cut: false
                };
                count
            ]),
            source_gap: None,
        }
    }

    #[test]
    fn repeat_requires_exact_batch_and_preserves_distinct_identical_lines() {
        let mut ring = Ring::default();
        assert_eq!(ring.ingest(entries(1, 2, "same"), [1; 32]), Some(3));
        assert_eq!(ring.ingest(entries(1, 2, "same"), [1; 32]), Some(3));
        assert_eq!(ring.ingest(entries(1, 2, "else"), [2; 32]), None);
        assert_eq!(ring.ingest(entries(4, 1, "jump"), [2; 32]), None);
        let page = ring.page(1).unwrap();
        assert_eq!(&**page.entries[0].text, "same");
        assert_eq!(page.entries[0].sequence, 1);
        assert_eq!(page.entries[1].sequence, 2);
        assert!(!page.entries[1].cut);
        assert_eq!(page.next, 3);
        assert!(ring.page(4).is_none());
    }

    #[test]
    fn eviction_is_explicit_and_source_gap_does_not_hide_preceding_lines() {
        let mut ring = Ring::default();
        for start in (1..=1_024).step_by(MAX_LINES) {
            assert!(
                ring.ingest(entries(start, MAX_LINES, "same"), [1; 32])
                    .is_some()
            );
        }
        let page = ring.page(1).unwrap();
        assert!(page.gap == Some(Gap::Retention(25)));
        assert_eq!(page.entries[0].sequence, 25);
        assert_eq!(page.entries.len(), PAGE_ENTRIES);
        assert_eq!(
            ring.ingest(
                Chunk {
                    first_sequence: 1_025,
                    entries: None,
                    source_gap: Some(SourceGap {
                        next_sequence: 2_000
                    }),
                },
                [2; 32]
            ),
            Some(2_000)
        );
        assert_eq!(ring.ingest(entries(2_000, 1, "next"), [3; 32]), Some(2_001));
        let page = ring.page(1_024).unwrap();
        assert!(page.gap.is_none());
        assert_eq!(page.next, 1_025);
        let after_gap = ring.page(1_025).unwrap();
        assert!(after_gap.gap == Some(Gap::SourceDropped(1_026)));
        assert_eq!(after_gap.entries[0].sequence, 1_026);
    }

    #[test]
    fn line_and_byte_caps_are_independent() {
        let mut ring = Ring::default();
        let line = "a".repeat(4_096);
        assert!(ring.ingest(entries(1, 8, &line), [1; 32]).is_none());
        for start in (1..=70).step_by(7) {
            assert!(ring.ingest(entries(start, 7, &line), [1; 32]).is_some());
        }
        let page = ring.page(1).unwrap();
        assert!(page.gap == Some(Gap::Retention(8)));
        assert_eq!(page.entries.len(), 15);
        assert!(ring.bytes <= RING_BYTES);
    }
}
