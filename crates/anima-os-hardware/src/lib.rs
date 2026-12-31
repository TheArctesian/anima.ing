//! The hardware check of Anima OS (AOS-050): which GPU hardware profiles a computer needs.

pub mod pci;
pub mod profiles;
pub mod safe_graphics;

pub use profiles::{Detection, Profile, ProfileSet, Warning, compare, detect};
