//! The tests of the jobs program: real rootless containers on Linux, and the sandbox profile of the
//! native jobs on a Mac.

#[cfg(target_os = "linux")]
mod containers;
#[cfg(target_os = "macos")]
mod native;
