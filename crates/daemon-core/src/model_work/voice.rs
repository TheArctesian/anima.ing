//! The models of voice control (`contracts/compute/voice-models.md`): the switch at the machine, the policy that
//! stays in force while the hub is away, and the file that the voice program reads. Pure.

pub mod published;
pub mod standing;
pub mod switch;
#[cfg(test)]
mod tests;
