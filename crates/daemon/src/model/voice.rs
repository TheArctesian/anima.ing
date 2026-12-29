//! The models of voice control (`contracts/compute/voice-models.md`): the daemon loads them by itself while a
//! person has them on at the machine, also with no hub and on battery (VOC-044, VOC-045).

mod agreed;
pub mod command;
mod keeper;
pub mod policy;
mod records;
pub mod switch;

pub use agreed::read as agree;
pub use keeper::keep;
pub(in crate::model) use records::heard;
