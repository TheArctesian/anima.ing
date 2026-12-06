use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

const MAX_REMOVALS: usize = 64;
const MAX_LABEL: usize = 160;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhoneCleanupReceipt {
    pub id: Uuid,
    pub removed: Vec<PhoneRemoval>,
}

impl PhoneCleanupReceipt {
    #[must_use]
    pub fn valid(&self) -> bool {
        if self.id.is_nil() || self.removed.len() > MAX_REMOVALS {
            return false;
        }
        let mut seen = HashSet::with_capacity(self.removed.len());
        self.removed
            .iter()
            .all(|item| item.valid() && seen.insert(item))
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum PhoneRemoval {
    App { identifier: String },
    File { relative_name: String },
}

impl PhoneRemoval {
    fn valid(&self) -> bool {
        match self {
            Self::App { identifier } => label(identifier) && identifier.split('.').all(segment),
            Self::File { relative_name } => {
                label(relative_name) && relative_name.split('/').all(segment)
            }
        }
    }
}

fn label(text: &str) -> bool {
    !text.is_empty() && text.len() <= MAX_LABEL
}

fn segment(part: &str) -> bool {
    !part.is_empty()
        && !matches!(part, "." | "..")
        && part
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::wire::{DeviceReport, WorkState, WorkType};

    #[test]
    fn a_phone_receipt_only_completes_reclaim_with_bounded_nonduplicated_removals() {
        let id = Uuid::from_u128(1);
        let report = |removed| {
            serde_json::from_value::<DeviceReport>(json!({
                "status": "phone_clean",
                "lease": id,
                "generation": 2,
                "receipt": { "id": id, "removed": removed },
            }))
            .unwrap()
        };
        let app = json!({ "kind": "app", "identifier": "ing.anima.sandbox" });
        let file = json!({ "kind": "file", "relative_name": "fixtures/output.txt" });
        let complete = report(vec![app.clone(), file.clone()]);
        assert!(complete.fits(WorkType::DeviceReclaim, WorkState::Done));
        assert!(!complete.fits(WorkType::DevicePrepare, WorkState::Done));
        assert!(!complete.fits(WorkType::DeviceReclaim, WorkState::Running));
        for removed in [
            vec![app.clone(), app],
            vec![json!({ "kind": "file", "relative_name": "../outside" })],
            vec![json!({ "kind": "file", "relative_name": "/outside" })],
            vec![file; MAX_REMOVALS + 1],
        ] {
            assert!(!report(removed).fits(WorkType::DeviceReclaim, WorkState::Done));
        }
    }
}
