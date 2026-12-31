//! `samples/` is what the builders of the console and the hub read. Each file must be exactly what
//! the program writes for the type it belongs to.
use std::{collections::BTreeSet, fs, path::PathBuf};

use anima_os_backup::work::SameJob;
use anima_os_backup::{
    Failure, Reason,
    answer::{
        Adopted, CancelAsked, Checked, Cleaned, Copies, Files, NewKey, OnePlace, PeopleBack,
        PeopleInCopy, Places, Plan, RestoreDone, Runs, Status, reply,
    },
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

fn folder() -> PathBuf {
    concat!(env!("CARGO_MANIFEST_DIR"), "/samples").into()
}

fn sample(name: &str) -> Value {
    serde_json::from_slice(&fs::read(folder().join(name)).unwrap()).unwrap()
}

fn written<T: DeserializeOwned + Serialize>(name: &str) -> Value {
    let data: T = serde_json::from_value(sample(name)["data"].take())
        .unwrap_or_else(|error| panic!("{name}: {error}"));
    serde_json::from_str(&reply(&Ok(data)).unwrap()).unwrap()
}

#[test]
fn each_sample_is_what_the_program_writes() {
    for file in fs::read_dir(folder()).unwrap() {
        let name = file.unwrap().file_name().into_string().unwrap();
        let again = match &*name {
            "adopt.json" => written::<Adopted>(&name),
            "cancel.json" => written::<CancelAsked>(&name),
            "cleanup-held.json" => written::<Cleaned>(&name),
            "copies.json" => written::<Copies>(&name),
            "files.json" => written::<Files>(&name),
            "job-repeated.json" => written::<SameJob>(&name),
            "place-add.json" | "test.json" => written::<OnePlace>(&name),
            "people.json" => written::<PeopleInCopy>(&name),
            "restore-people.json" => written::<PeopleBack>(&name),
            "place-list.json" => written::<Places>(&name),
            "plan.json" => written::<Plan>(&name),
            "recovery-check.json" => written::<Checked>(&name),
            "recovery-create.json" => written::<NewKey>(&name),
            "restore.json" | "restore-server.json" => written::<RestoreDone>(&name),
            "run.json" | "run-all.json" | "run-due.json" => written::<Runs>(&name),
            "error.json" => {
                let away: Result<(), _> = Err(Failure::from(Reason::TargetAway));
                serde_json::from_str(&reply(&away).unwrap()).unwrap()
            }
            status if status.starts_with("status-") => written::<Status>(status),
            other => panic!("{other} has no type"),
        };
        assert_eq!(again, sample(&name), "{name}");
    }
}

#[test]
fn a_status_sample_exists_for_each_state_that_the_console_draws() {
    let found: BTreeSet<_> = fs::read_dir(folder())
        .unwrap()
        .filter_map(|file| file.unwrap().file_name().into_string().ok())
        .filter(|name| name.starts_with("status-"))
        .map(|name| sample(&name)["data"]["state"].as_str().unwrap().to_owned())
        .collect();
    let drawn = [
        "failed",
        "incomplete",
        "late",
        "needs_person",
        "not_set_up",
        "ok",
        "running",
        "target_away",
    ];
    assert!(
        drawn.iter().all(|state| found.contains(*state)),
        "{found:?}"
    );
}
