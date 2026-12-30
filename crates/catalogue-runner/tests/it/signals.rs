use std::{thread, time::Duration};

use catalogue_runner::stop::Stop;
use rustix::process::{Signal, getpid, kill_process};

#[test]
fn host_047_a_signal_asks_for_the_end_and_does_not_kill_the_runner() {
    let stop = Stop::at_signals().expect("the signals");
    assert!(!stop.asked());
    kill_process(getpid(), Signal::TERM).expect("a signal to this process");
    for _ in 0..200 {
        if stop.asked() {
            return;
        }
        thread::sleep(Duration::from_millis(20));
    }
    panic!("the signal did not ask for the end");
}
