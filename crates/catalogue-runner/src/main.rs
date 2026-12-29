//! `catalogue-runner ENTRY` tests one shipped entry and writes its report to the standard output.
//! It ends with 0 for passed, 1 for failed, 2 for not run and 64 for a wrong call.

#[cfg(unix)]
fn main() -> std::process::ExitCode {
    unix::main()
}

#[cfg(not(unix))]
fn main() -> std::process::ExitCode {
    eprintln!("The test runs on Linux only.");
    std::process::ExitCode::from(2)
}

#[cfg(unix)]
mod unix {
    use std::{env, path::PathBuf, process::ExitCode};

    use catalogue_runner::{
        disposable::Host,
        report::{Outcome, Report},
        stop::Stop,
        trial::{self, Bench},
    };

    const NOT_RUN: u8 = 2;
    const WRONG_CALL: u8 = 64;

    pub(super) fn main() -> ExitCode {
        let arguments: Vec<String> = env::args().skip(1).collect();
        let [name] = arguments.as_slice() else {
            eprintln!("Usage: catalogue-runner ENTRY");
            return ExitCode::from(WRONG_CALL);
        };
        match tested(name) {
            Ok(report) => written(&report),
            Err((code, message)) => {
                eprintln!("{message}");
                ExitCode::from(code)
            }
        }
    }

    fn tested(name: &str) -> Result<Report, (u8, String)> {
        let not_run = |message: String| (NOT_RUN, message);
        Host::read(|variable| env::var(variable).ok())
            .check()
            .map_err(|refused| not_run(format!("Not run: {refused}.")))?;
        let recipe = catalogue::shipped()
            .into_iter()
            .find(|recipe| recipe.folder == name)
            .ok_or_else(|| (WRONG_CALL, "The catalogue has no such entry.".to_owned()))?;
        let stop = Stop::at_signals()
            .map_err(|_| not_run("Not run: signals cannot be received.".to_owned()))?;
        let folder = env::var_os("RUNNER_TEMP").map_or_else(env::temp_dir, PathBuf::from);
        let bench = Bench::of_this_machine(folder, PathBuf::from("docker")).ok_or_else(|| {
            not_run("Not run: the memory of the machine is not known.".to_owned())
        })?;
        Ok(trial::run(&recipe, &bench, &stop))
    }

    fn written(report: &Report) -> ExitCode {
        match serde_json::to_string_pretty(report) {
            Ok(text) => println!("{text}"),
            Err(_) => return ExitCode::from(NOT_RUN),
        }
        match report.outcome {
            Outcome::Passed => ExitCode::SUCCESS,
            Outcome::Failed { .. } => ExitCode::FAILURE,
            Outcome::NotRun { .. } => ExitCode::from(NOT_RUN),
        }
    }
}
