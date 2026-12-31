//! The end of a tree (WKS-058): it needs no live thread, but the launch must be of this computer.

use super::*;
use crate::config::{Config, origin::Origin};

fn settled(admission: Admission) -> Option<ReceiptOutcome> {
    match admission {
        Admission::Existing(consumed) => Some(outcome(consumed)),
        Admission::Effect(_) => None,
    }
}

#[test]
fn wks_058_the_end_of_a_tree_is_taken_also_after_its_thread_ended() {
    let running = Running::start();
    let store = Store::at(&running.home);
    let here = Config {
        hub: Origin::default_hub(),
        device: running.saved.request().device,
        device_name: "fixture".to_owned(),
    };
    let tree = json!({"kind": "stop_tree"});
    let first = running.command(1, &tree);
    let Admission::Effect(ticket) = store.admit_tree(&first, &here, Ok(())).unwrap() else {
        panic!("the tree of a live thread ends")
    };
    store
        .finish(ticket, ReceiptOutcome::Recorded { cause: () })
        .unwrap();
    let again = running.command(2, &tree);
    assert_eq!(
        settled(store.admit_tree(&again, &here, Ok(())).unwrap()),
        None,
        "the thread ended, and one below it can work"
    );
}

#[test]
fn wks_058_the_end_of_a_tree_is_refused_for_a_launch_of_another_or_a_folder_taken_away() {
    let running = Running::start();
    let store = Store::at(&running.home);
    let config = |device| Config {
        hub: Origin::default_hub(),
        device,
        device_name: "fixture".to_owned(),
    };
    let here = config(running.saved.request().device);
    let tree = json!({"kind": "stop_tree"});
    let refused = |cause| Some(ReceiptOutcome::Refused { cause });
    let mut foreign = running.command(1, &tree);
    foreign.owner.account = Uuid::from_u128(77);
    let answer = store.admit_tree(&foreign, &here, Ok(())).unwrap();
    assert_eq!(settled(answer), refused(Cause::ThreadUnknown));
    let moved = config(Uuid::from_u128(78));
    let answer = store.admit_tree(&running.command(2, &tree), &moved, Ok(()));
    assert_eq!(settled(answer.unwrap()), refused(Cause::ThreadUnknown));
    let gone = Err(Cause::FolderNotPermitted);
    let answer = store.admit_tree(&running.command(3, &tree), &here, gone);
    assert_eq!(settled(answer.unwrap()), refused(Cause::FolderNotPermitted));
}
