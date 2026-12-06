use serde::{Deserialize, Serialize};

const MAX_REPORT_BYTES: usize = 4_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::threads) struct ReportWords {
    pub(super) found: String,
    pub(super) remaining: String,
    pub(super) reference: Option<String>,
}

impl ReportWords {
    pub(super) fn valid(&self) -> bool {
        let parts = [&self.found, &self.remaining];
        parts
            .iter()
            .all(|part| !part.trim().is_empty() && clean(part))
            && self.reference.as_ref().is_none_or(|part| clean(part))
            && self.found.len()
                + self.remaining.len()
                + self.reference.as_ref().map_or(0, String::len)
                <= MAX_REPORT_BYTES
    }
}

fn clean(part: &str) -> bool {
    part.chars()
        .all(|ch| !ch.is_control() || ch == '\t' || ch == '\n')
}
