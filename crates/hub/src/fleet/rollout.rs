//! The rules of a release rollout (ROL-023 to ROL-028, ROL-039 to ROL-041; K8 Section 8) and the
//! releases that it gives (`release`). The rules read no clock, no database and no network (CQ-021);
//! only `release` reads the release host and its own folder.

mod instruction;
mod membership;
mod model;
mod path;
mod progress;
pub mod release;
mod said;
mod state;
mod steps;
#[cfg(test)]
mod tests;

pub use instruction::{Aim, Instruction, instruction};
pub use membership::{LeftOut, place};
pub use model::{Cause, Machine, Outcome, Reach, Release, Said, Target, Try};
pub use path::next_hop;
pub use progress::{Next, Pace, Rollout, Standing, Step, next, standing};
pub use said::{said, target_named};
pub use state::{Aimed, State, state};
pub use steps::{first_machine, step_size, steps};
