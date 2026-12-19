//! The hub runner needs the Linux container and process controls of K12.

#[cfg(target_os = "linux")]
#[path = "main/linux.rs"]
mod linux;

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    linux::run()
}

#[cfg(not(target_os = "linux"))]
fn main() -> std::process::ExitCode {
    eprintln!("anima-runner requires a Linux container.");
    std::process::ExitCode::FAILURE
}
