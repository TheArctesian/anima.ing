//! How the program of a thread ended, in one word (THR-296, task TH235).

use agent_threads::control::{
    Change,
    ProgramEnd::{Asked, Error, Finished, Killed},
};

use super::{super::thread::Step, held_claude};

#[test]
fn thr_296_the_end_of_a_program_is_one_word_and_a_request_to_end_it_comes_first() {
    let cases = [
        ((Some(0), None), Some(Finished)),
        ((Some(1), None), Some(Error)),
        ((None, Some(9)), Some(Killed)),
        ((None, None), None),
    ];
    for ((code, signal), expected) in cases {
        let mut thread = held_claude();
        let steps = thread.exited(code, signal);
        assert_eq!(thread.row.end, expected);
        assert!(steps.iter().any(|step| matches!(
            step, Step::Change(Change::State { row, .. }) if row.end == expected
        )));
        let mut stopped = held_claude();
        stopped.end_asked();
        stopped.exited(code, signal);
        assert_eq!(stopped.row.end, Some(Asked));
    }
    let mut silent = held_claude();
    silent.ended_because("It said nothing.".to_owned());
    assert_eq!(silent.row.end, Some(Error));
    let mut lost = held_claude();
    lost.lost();
    assert_eq!(lost.row.end, None);
}
