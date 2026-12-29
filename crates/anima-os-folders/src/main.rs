use std::process::ExitCode;

#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!("Anima OS folders require Linux.");
    ExitCode::FAILURE
}

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    use anima_os_folders::{broker, command};
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let done = match words[..] {
        ["broker"] => broker::serve().map(|()| true),
        ["daily"] => {
            let wait = || std::thread::sleep(std::time::Duration::from_secs(30));
            command::daily::run(broker::ask, wait).map(|failed| {
                for folder in &failed {
                    eprintln!("anima-os-folders: not done today: {folder}");
                }
                failed.is_empty()
            })
        }
        _ => command::parse(&words).and_then(|request| {
            let reply = broker::ask(&request)?;
            println!("{reply}");
            Ok(reply["ok"] == true)
        }),
    };
    match done {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("anima-os-folders: {error}");
            ExitCode::FAILURE
        }
    }
}
