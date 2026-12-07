//! The tests of the jobs program: real rootless containers on Linux with the rules of its unit and
//! its socket, and the sandbox profile of the native jobs on a Mac.

#[cfg(target_os = "linux")]
mod containers;
#[cfg(target_os = "macos")]
mod native;
#[cfg(target_os = "linux")]
mod rules;
#[cfg(target_os = "linux")]
mod socket;
