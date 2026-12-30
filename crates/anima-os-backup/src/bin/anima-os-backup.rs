use std::process::ExitCode;

#[cfg(unix)]
fn main() -> ExitCode {
    use anima_os_backup::{
        Clock, Engine,
        command::{answer, parse, refusal},
        work::{Backup, FoldersProgram, Linux, Paths, SharingProgram},
    };
    let words: Vec<String> = std::env::args().skip(1).collect();
    let paths = Paths::default();
    let folders = FoldersProgram("anima-os-folders".into());
    let people = SharingProgram("anima-os-sharing".into());
    // The package of this program sets each of them.
    let restic = std::env::var_os("ANIMA_RESTIC").unwrap_or_else(|| "restic".into());
    let engine = Engine::new(restic.into(), paths.cache());
    let clock = || Clock {
        now: chrono::Utc::now(),
        set: std::path::Path::new("/run/systemd/timesync/synchronized").exists(),
    };
    let backup = Backup {
        paths: &paths,
        engine: &engine,
        host: &Linux,
        shared: &folders,
        people: &people,
        clock: &clock,
    };
    let (text, reason) = match parse(&words) {
        Ok(command) => answer(&backup, command),
        Err(failure) => refusal(failure),
    };
    println!("{text}");
    reason.map_or(ExitCode::SUCCESS, |reason| {
        eprintln!("anima-os-backup: {}", reason.word());
        ExitCode::from(reason.exit_status())
    })
}

#[cfg(not(unix))]
fn main() -> ExitCode {
    eprintln!("Anima OS backups require Linux.");
    ExitCode::FAILURE
}
