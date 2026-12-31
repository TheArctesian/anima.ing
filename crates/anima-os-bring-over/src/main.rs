use std::process::ExitCode;

#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!("Anima OS copies require Linux.");
    ExitCode::FAILURE
}

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    use anima_os_bring_over::{Error, command, host::Linux, work::Setting};
    use rustix::process::{Resource, Rlimit, geteuid, setrlimit};

    // A crash must not write the memory, which can hold a password, to a file.
    let no_core = Rlimit {
        current: Some(0),
        maximum: Some(0),
    };
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let result = if !geteuid().is_root() || setrlimit(Resource::Core, no_core).is_err() {
        Err(Error::BadRequest(
            "Only root can copy files to this server.",
        ))
    } else {
        let setting = Setting::of_this_server(&Linux);
        command::act(&setting, &words, std::io::stdin().lock())
    };
    println!("{}", command::reply(&result));
    if result.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
