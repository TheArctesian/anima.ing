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
        ["daily"] => command::daily::run(broker::ask, std::thread::sleep).map(|failed| {
            for folder in &failed {
                eprintln!("anima-os-folders: not done today: {folder}");
            }
            failed.is_empty()
        }),
        ["make-room"] => command::daily::make_room(broker::ask, std::thread::sleep).map(|step| {
            println!("{step}");
            true
        }),
        ["request"] => Ok(show(&command::request(std::io::stdin(), broker::ask))),
        _ => command::parse(&words)
            .and_then(|request| broker::ask(&request))
            .map(|reply| show(&reply)),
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

#[cfg(target_os = "linux")]
fn show(reply: &serde_json::Value) -> bool {
    println!("{reply}");
    reply["ok"] == true
}
