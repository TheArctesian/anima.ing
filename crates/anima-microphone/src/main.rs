//! `anima-microphone <socket>`: connects to the desktop application, which starts it, and records only while it is told to.
//! It opens no connection to a network, writes no file, and says nothing about the audio.

#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    use anima_microphone::{caller, recording};
    use std::{os::unix::net::UnixStream, process::ExitCode};

    let mut arguments = std::env::args_os().skip(1);
    let (Some(path), None) = (arguments.next(), arguments.next()) else {
        eprintln!("anima-microphone: only the Anima application starts this program");
        return ExitCode::from(2);
    };
    let Ok(stream) = UnixStream::connect(path) else {
        eprintln!("anima-microphone: the application does not answer");
        return ExitCode::FAILURE;
    };
    if !caller::is(&stream, caller::Expected::Application) {
        eprintln!("anima-microphone: the program that started this one is not Anima");
        return ExitCode::FAILURE;
    }
    match recording::run(stream) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("anima-microphone: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("anima-microphone: this program is only for macOS");
}
