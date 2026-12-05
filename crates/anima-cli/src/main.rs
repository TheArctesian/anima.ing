use std::process::ExitCode;

use anima_cli::environment::Environment;

#[cfg(target_os = "linux")]
#[path = "auth/session_bus.rs"]
mod session_bus;

fn main() -> ExitCode {
    #[cfg(target_os = "linux")]
    if session_bus::reconnect().is_err() {
        eprintln!("error: Could not restart anima with access to the Linux key store.");
        return ExitCode::FAILURE;
    }
    run()
}

#[tokio::main(flavor = "current_thread")]
async fn run() -> ExitCode {
    anima_cli::cli::run(std::env::args_os().collect(), Environment::from_process()).await
}
