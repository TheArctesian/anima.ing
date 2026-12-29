//! The messages between the desktop application and the one program that can use the microphone (VOC-041).
//! No audio goes to a file, a log or a network: it goes only over the private socket that the application gives.

pub mod caller;
pub mod message;
#[cfg(target_os = "macos")]
mod native;
#[cfg(target_os = "macos")]
pub mod recording;
