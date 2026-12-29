//! Fixed commands in one root shell, so that the person gives the password one time, also when a
//! download between two commands takes longer than `sudo` remembers it.

use std::fmt::Write as _;
use std::io::{self, BufRead as _};
use std::time::Duration;

use super::step::{Question, Step, run_step};

pub const SHELL: &str = "/bin/sh";
const SUDO: &str = "/usr/bin/sudo";

/// `fail` names the command that failed on standard error, then ends the script.
const START: &str = "set -u
PATH=/usr/sbin:/usr/bin:/sbin:/bin
export PATH
fail() { printf 'anima: this command as root did not succeed: %s\\n' \"$1\" >&2; exit 1; }
";

/// The shell text of `steps`: it stops at the first failure of a step that must not fail, and
/// tries a step with retries again after each pause. `clean` runs at its end, also after a failure
/// or an interrupt.
#[must_use]
pub fn script(steps: &[Step], clean: &[Step]) -> String {
    let mut text = String::from(START);
    if !clean.is_empty() {
        let _ = write!(
            text,
            "clean() {{\n{}}}\ntrap clean EXIT\ntrap 'exit 130' INT HUP TERM\n",
            lines(clean)
        );
    }
    text.push_str(&lines(steps));
    text
}

fn lines(steps: &[Step]) -> String {
    let mut text = String::new();
    for step in steps {
        let line = std::iter::once(step.program)
            .chain(step.args.iter().map(String::as_str))
            .map(quoted)
            .collect::<Vec<_>>()
            .join(" ");
        let end = ending(step);
        if step.retries.is_empty() {
            let _ = writeln!(text, "{line} || {end}");
            continue;
        }
        text.push_str("ok=0\n");
        for pause in step.retries {
            let pause = pause.as_secs().max(1);
            let _ = writeln!(
                text,
                "[ \"$ok\" = 1 ] || {{ {line} && ok=1 || sleep {pause}; }}"
            );
        }
        let _ = writeln!(text, "[ \"$ok\" = 1 ] || {line} || {end}");
    }
    text
}

/// What the script does when `step` fails.
fn ending(step: &Step) -> String {
    if step.may_fail {
        return "true".to_owned();
    }
    let fail = format!("fail {}", quoted(&shown(step)));
    if step.undo.is_empty() {
        return fail;
    }
    let files: Vec<String> = step.undo.iter().copied().map(quoted).collect();
    format!("{{ '/bin/rm' '-f' {}; {fail}; }}", files.join(" "))
}

/// The line of a step as the terminal shows it.
#[must_use]
pub fn shown(step: &Step) -> String {
    std::iter::once(step.program)
        .chain(step.args.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Shows `heading` and `steps` on standard error.
pub fn show(heading: &str, steps: &[Step]) {
    eprintln!("{heading}");
    for step in steps {
        eprintln!("  {}", shown(step));
    }
}

/// Asks `question` in the terminal. No flag answers it for a script (R-327).
#[must_use]
pub fn agreed(question: Question<'_>) -> bool {
    eprint!("{}", question.text);
    let mut line = String::new();
    io::stdin().lock().read_line(&mut line).is_ok() && question.accepts(&line)
}

/// Runs `script` as root: through one `sudo`, or as it is when this process is root (`is_root`).
/// `Ok(false)` is a command that failed.
///
/// # Errors
/// The I/O error when the shell does not start or does not end before `deadline`.
pub fn run(script: String, is_root: bool, deadline: Duration) -> io::Result<bool> {
    let mut step = if is_root {
        Step::new(SHELL, &["-c"])
    } else {
        Step::new(SUDO, &[SHELL, "-c"])
    };
    step.args.push(script);
    run_step(&step, deadline)
}

/// One word for the shell, in single quotes.
#[must_use]
pub fn quoted(word: &str) -> String {
    format!("'{}'", word.replace('\'', r"'\''"))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::units::step::STEP_DEADLINE;

    const PAUSES: &[Duration] = &[Duration::from_secs(1); 3];

    fn sh(text: &str) -> Step {
        Step::new(SHELL, &["-c", text])
    }

    fn ran(steps: &[Step], clean: &[Step]) -> bool {
        run(script(steps, clean), true, STEP_DEADLINE).expect("the shell")
    }

    #[test]
    fn h32_the_script_quotes_each_word_and_stops_at_a_step_that_must_not_fail() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = |name: &str| folder.path().join(name);
        let touch = |name: &str| Step::new("/usr/bin/touch", &[&file(name).to_string_lossy()]);
        let mut may_fail = sh("exit 4");
        may_fail.may_fail = true;
        assert!(ran(&[may_fail, touch("it's $HOME")], &[]));
        assert!(file("it's $HOME").exists());
        assert!(!ran(&[sh("exit 4"), touch("after")], &[touch("cleaned")]));
        assert!(!file("after").exists());
        assert!(file("cleaned").exists(), "also after a failure");
    }

    #[test]
    fn h32_a_step_that_fails_takes_its_files_back_and_one_that_succeeds_keeps_them() {
        const FILE: &str = "/tmp/anima-root-shell-undo-test";
        std::fs::write(FILE, "x").expect("written");
        let mut step = sh("exit 0");
        step.undo = &[FILE];
        assert!(ran(&[step], &[]));
        assert!(std::path::Path::new(FILE).exists());
        let mut step = sh("exit 1");
        step.undo = &[FILE];
        assert!(!ran(&[step], &[]));
        assert!(!std::path::Path::new(FILE).exists());
    }

    #[test]
    fn h32_a_step_with_retries_runs_until_it_succeeds() {
        let folder = tempfile::tempdir().expect("a folder");
        let count = folder.path().join("count");
        let mut step = sh(&format!(
            "echo run >> {0}; [ $(wc -l < {0}) -ge 2 ]",
            count.display()
        ));
        step.retries = PAUSES;
        assert!(ran(&[step], &[]));
        let runs = std::fs::read_to_string(count).expect("written");
        assert_eq!(runs.lines().count(), 2);
    }
}
