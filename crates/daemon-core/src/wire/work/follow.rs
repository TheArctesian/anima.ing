//! A named K10 target and its private follow projection.

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ContainerFollow {
    pub container: String,
    pub tail: u16,
}

impl ContainerFollow {
    #[must_use]
    pub fn valid(&self) -> bool {
        self.tail <= 1_000
            && self.container.len() == 64
            && self
                .container
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    }
}

pub mod report {
    use serde::{Deserialize, Serialize};

    pub const MAX_LINES: usize = 64;
    pub const MAX_BYTES: usize = 32 * 1024;
    pub const MAX_LINE_BYTES: usize = 4 * 1024;

    #[derive(Deserialize, Serialize)]
    #[serde(deny_unknown_fields, rename_all = "camelCase")]
    pub struct Accepted {
        pub next_source_sequence: u64,
        pub remaining_seconds: u64,
    }

    /// Raw operator-only lines. This type deliberately has no Debug representation.
    #[derive(Deserialize, Serialize)]
    #[serde(deny_unknown_fields, rename_all = "camelCase")]
    pub struct Chunk {
        pub first_sequence: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub entries: Option<Vec<Line>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub source_gap: Option<SourceGap>,
    }

    #[derive(Clone, Deserialize, Serialize)]
    #[serde(deny_unknown_fields)]
    pub struct Line {
        pub text: String,
        pub cut: bool,
    }

    impl Line {
        #[must_use]
        pub fn bytes(&self) -> usize {
            self.text.len() + 1
        }

        #[must_use]
        pub fn valid(&self) -> bool {
            self.text.len() <= MAX_LINE_BYTES
                && self.text.chars().all(|ch| ch == '\t' || !ch.is_control())
        }
    }

    #[derive(Deserialize, Serialize)]
    #[serde(deny_unknown_fields, rename_all = "camelCase")]
    pub struct SourceGap {
        pub next_sequence: u64,
    }

    impl Chunk {
        #[must_use]
        pub fn valid(&self) -> bool {
            self.first_sequence > 0
                && match (&self.entries, &self.source_gap) {
                    (Some(lines), None) => {
                        lines.len() <= MAX_LINES
                            && lines.iter().all(Line::valid)
                            && lines.iter().map(Line::bytes).sum::<usize>() <= MAX_BYTES
                            && self
                                .first_sequence
                                .checked_add(lines.len() as u64)
                                .is_some()
                    }
                    (None, Some(gap)) => gap.next_sequence > self.first_sequence,
                    _ => false,
                }
        }
    }
}
