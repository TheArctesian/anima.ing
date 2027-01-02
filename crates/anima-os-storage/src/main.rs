use std::process::ExitCode;

#[cfg(target_os = "linux")]
mod linux {
    use anima_os_storage::Result;
    use serde::Serialize;
    use std::{ffi::OsString, process::ExitCode};

    const USAGE: &str = "Usage: anima-os-storage [inventory | drives [--save | --saved] | usage [--save | --saved] | protect plan --drive ID | protect apply | replace plan --drive ID | replace apply | operation status | operation resume]";

    pub fn main() -> ExitCode {
        let arguments: Vec<_> = std::env::args_os()
            .skip(1)
            .map(|argument| {
                argument
                    .into_string()
                    .unwrap_or_else(|_: OsString| "?".to_owned())
            })
            .collect();
        let words: Vec<_> = arguments.iter().map(String::as_str).collect();
        if let Some(code) = anima_os_storage::protection::command(&words) {
            return code;
        }
        let result = match words.as_slice() {
            [] => anima_os_storage::mount_recorded(),
            ["inventory"] => print(anima_os_storage::inventory()),
            ["drives"] => print(anima_os_storage::drives()),
            ["drives", "--save"] => anima_os_storage::save_drives().map(drop),
            ["drives", "--saved"] => print(anima_os_storage::saved_drives()),
            // For the unit in `os/modules/drives.nix`.
            ["drives", "--watch"] => anima_os_storage::watch_drives(),
            ["usage"] => print(anima_os_storage::usage()),
            ["usage", "--save"] => anima_os_storage::save_usage().map(drop),
            ["usage", "--saved"] => print(anima_os_storage::saved_usage()),
            _ => {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            }
        };
        match result {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        }
    }

    /// Before the first kept reading this prints `null`.
    fn print(value: Result<impl Serialize>) -> Result<()> {
        println!("{}", serde_json::to_string(&value?)?);
        Ok(())
    }
}

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    linux::main()
}

#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!("Anima OS storage requires Linux.");
    ExitCode::FAILURE
}
