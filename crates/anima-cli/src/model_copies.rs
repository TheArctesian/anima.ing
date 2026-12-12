//! `anima model pull`, `anima model remove` and `anima model copies`: the copies of the model
//! variants on the machines (task L1-7; PULL-001, PULL-007, PULL-009); `anima model found`,
//! `find` and `use`: the models that a machine found where they are (task L1-22, PULL-012); `anima model
//! pin` and `unpin`: how long a machine keeps a copy loaded (task L1-16, FIT-023); `anima model validate` and
//! `combinations`: the validation of a copy and the list of the combinations (task L1-8, CMP-006, RTC-007).

pub mod combinations;
pub mod copies;
pub mod documents;
pub mod found;
pub mod keep;
pub(crate) mod policy;
pub mod pull;
pub mod remove;
pub mod validate;

pub use combinations::CombinationsArgs;
pub use copies::CopiesArgs;
pub use found::{FindArgs, FoundArgs, UseArgs};
pub use keep::KeepArgs;
pub use pull::PullArgs;
pub use remove::RemoveArgs;
pub use validate::ValidateArgs;

use crate::output::text::enum_name;

/// The state of a copy as a table shows it, with the progress of a pull that runs.
fn state_cell(state: &impl serde::Serialize, progress: Option<(f64, f64, Option<f64>)>) -> String {
    let name = enum_name(state);
    let Some((bytes, total, left)) = progress else {
        return name;
    };
    let percent = if total > 0.0 {
        bytes * 100.0 / total
    } else {
        0.0
    };
    match left {
        Some(seconds) => format!("{name} {percent:.0}%, {seconds:.0} s left"),
        None => format!("{name} {percent:.0}%"),
    }
}
