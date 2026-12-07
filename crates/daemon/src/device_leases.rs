//! Node-local device lease adapters. K10 work selects the enrolled platform.

#[cfg(target_os = "macos")]
pub mod ios;
