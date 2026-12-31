//! A program that can need longer than its caller may wait.
//!
//! The write of a whole Btrfs drive cannot be ended from outside: a killed program stays until the
//! drive is done. So it goes on, and a later call asks for its result.
use std::{
    cell::RefCell,
    io,
    process::{Child, Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

const PAUSE: Duration = Duration::from_millis(20);

#[derive(Default)]
pub struct Background(RefCell<Option<Child>>);

impl Background {
    /// Whether the program succeeded, or `None` when it still runs after `limit`. It starts only
    /// when no earlier one runs.
    pub fn wait(&self, mut program: Command, limit: Duration) -> io::Result<Option<bool>> {
        let started = Instant::now();
        let mut running = self.0.borrow_mut();
        let mut child = match running.take() {
            Some(child) => child,
            None => program.stdin(Stdio::null()).spawn()?,
        };
        loop {
            if let Some(status) = child.try_wait()? {
                return Ok(Some(status.success()));
            }
            if started.elapsed() >= limit {
                *running = Some(child);
                return Ok(None);
            }
            sleep(PAUSE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Background;
    use std::{process::Command, time::Duration};

    #[test]
    fn a_long_program_goes_on_and_a_later_call_gets_its_result() {
        let program = |script: &str| {
            let mut shell = Command::new("sh");
            shell.args(["-c", script]);
            shell
        };
        let (short, long) = (Duration::ZERO, Duration::from_mins(1));
        let background = Background::default();
        assert_eq!(
            background.wait(program("sleep 1; exit 3"), short).unwrap(),
            None
        );
        // The first one gives the result, and not this one.
        assert_eq!(
            background.wait(program("exit 0"), long).unwrap(),
            Some(false)
        );
        assert_eq!(
            background.wait(program("exit 0"), long).unwrap(),
            Some(true)
        );
    }
}
