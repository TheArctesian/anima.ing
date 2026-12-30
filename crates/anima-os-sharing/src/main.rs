use std::process::ExitCode;

#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!("Anima OS sharing requires Linux.");
    ExitCode::FAILURE
}

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    use anima_os_sharing::broker;
    use rustix::process::{Resource, Rlimit, setrlimit};

    // A crash must not write the memory, which can hold the keys of passwords, to a file.
    let no_core = Rlimit {
        current: Some(0),
        maximum: Some(0),
    };
    if setrlimit(Resource::Core, no_core).is_err() {
        eprintln!("anima-os-sharing: The limit for a crash cannot be set.");
        return ExitCode::FAILURE;
    }
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let done = match words[..] {
        ["broker"] => broker::serve(),
        ["require-gate"] => broker::require_gate(),
        ["request"] => {
            let reply = broker::request(std::io::stdin());
            println!("{reply}");
            return if reply["ok"] == true {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            };
        }
        _ => {
            eprintln!(
                "anima-os-sharing request (one JSON request on standard input)
  | broker | require-gate (both only for the units of this program)"
            );
            return ExitCode::FAILURE;
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("anima-os-sharing: {error}");
            ExitCode::FAILURE
        }
    }
}
