//! The agent sessions of this computer as the hub sees them (THR-286 to THR-288, K8 Section 13):
//! the session files on disk ([`files`]), the reference that names a session with none of its
//! content ([`references`]), and the entries that answer a read ([`reads`]).
//!
//! Only [`files`] opens a file; the other two are pure and take what was read.

pub mod files;
pub mod reads;
pub mod references;
#[cfg(test)]
mod tests;
