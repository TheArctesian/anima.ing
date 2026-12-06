//! Node-local device lease adapters. K10 work selects the enrolled platform.

#[cfg(target_os = "macos")]
pub mod ios;

#[cfg(unix)]
pub mod android;

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) mod android_phone;

#[cfg(unix)]
mod screenshot;

#[cfg(unix)]
use std::num::NonZeroU32;
#[cfg(unix)]
use uuid::Uuid;

#[cfg(unix)]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct LeaseKey {
    pub lease: Uuid,
    pub generation: NonZeroU32,
}
