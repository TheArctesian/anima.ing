use crate::{Machine, NOW, draft, name, progress, source};
use anima_os_jobs::{AfterRestart, Job, Journal, Row, State, read};
use std::{
    fs,
    os::unix::fs::PermissionsExt as _,
    sync::atomic::{AtomicBool, Ordering},
    time::Instant,
};
use uuid::Uuid;

fn jobs(rows: &[Row]) -> Vec<&Job> {
    let job = |row: &'_ Row| matches!(row, Row::Job(_));
    rows.iter()
        .filter(|row| job(row))
        .map(|row| match row {
            Row::Job(job) => job.as_ref(),
            Row::Unreadable(_) => unreachable!("filtered"),
        })
        .collect()
}

fn unreadable(rows: &[Row]) -> Vec<Option<Uuid>> {
    rows.iter()
        .filter_map(|row| match row {
            Row::Unreadable(row) => Some(row.id),
            Row::Job(_) => None,
        })
        .collect()
}

#[test]
fn one_list_holds_the_jobs_of_all_owners_newest_first() {
    let machine = Machine::new();
    let old = machine.queued(AfterRestart::None);
    let folders = Journal::open(&machine.folders, name("folders")).expect("open");
    let new = Uuid::now_v7();
    folders
        .create(draft(new, "copy", AfterRestart::Resume), NOW + 1)
        .expect("create");
    let sources = [source("drives"), source("folders"), source("backup")];
    let rows = read(&machine.folders, &sources);
    let ids: Vec<_> = jobs(&rows).iter().map(|job| job.record.id).collect();
    assert_eq!(ids, [new, old]);
    assert!(unreadable(&rows).is_empty(), "an owner with no folder");
}

#[test]
fn running_work_has_progress_only_for_its_present_step() {
    let machine = Machine::new();
    let (_, mut worker) = machine.running(AfterRestart::None);
    worker.step(name("copying"), true, NOW).expect("step");
    let progress = progress(4, Some(10));
    worker.progress(progress, Instant::now()).expect("progress");
    assert_eq!(jobs(&machine.rows())[0].progress, Some(progress));
    worker.step(name("checking"), true, NOW).expect("step");
    assert_eq!(jobs(&machine.rows())[0].progress, None);
    let nonsense = crate::progress(11, Some(10));
    worker.progress(nonsense, Instant::now()).expect("progress");
    assert_eq!(jobs(&machine.rows())[0].progress, None);
}

#[test]
fn a_job_is_in_each_list_while_its_record_is_replaced() {
    let machine = Machine::new();
    let id = machine.queued(AfterRestart::None);
    let path = machine.record(id);
    let bytes = fs::read(&path).expect("record");
    let ends = AtomicBool::new(false);
    std::thread::scope(|threads| {
        threads.spawn(|| {
            while !ends.load(Ordering::Relaxed) {
                let pending = path.with_extension("pending");
                fs::write(&pending, &bytes).expect("pending");
                fs::set_permissions(&pending, fs::Permissions::from_mode(0o600)).expect("mode");
                fs::rename(&pending, &path).expect("replace");
            }
        });
        let missed = (0..5000).find(|_| jobs(&machine.rows()).len() != 1);
        ends.store(true, Ordering::Relaxed);
        assert_eq!(missed, None);
    });
}

#[test]
fn work_without_a_worker_is_shown_as_interrupted() {
    let machine = Machine::new();
    let (id, worker) = machine.running(AfterRestart::None);
    drop(worker);
    assert_eq!(jobs(&machine.rows())[0].record.state, State::Interrupted);
    fs::remove_dir_all(machine.volatile("")).expect("restart");
    assert_eq!(jobs(&machine.rows())[0].record.state, State::Interrupted);
    let saved = machine.state(id);
    assert_eq!(saved, State::Running, "the reader changes nothing");
}

#[test]
fn one_bad_file_is_one_row_and_the_rest_stays() {
    let machine = Machine::new();
    let good = machine.queued(AfterRestart::None);
    let text = fs::read_to_string(machine.record(good)).expect("read");
    let plant = |text: &str| {
        let id = Uuid::now_v7();
        fs::write(
            machine.record(id),
            text.replace(&good.to_string(), &id.to_string()),
        )
        .expect("plant");
        id
    };
    let mut bad = vec![
        plant("{"),
        plant(&text.replacen('{', "{\"command\":\"rm\",", 1)),
        plant(&text.replace("\"schema\":1", "\"schema\":2")),
        plant(&text.replace("drives", "backup")),
        plant(&text.replace("Drive in", "Drive\\nin")),
        plant(&format!("{text}{}", " ".repeat(16 * 1024))),
        plant(&text.replace("\"error\":null", "\"error\":\"lost\"")),
    ];
    let renamed = Uuid::now_v7();
    fs::write(machine.record(renamed), &text).expect("the record of another job");
    let link = plant(&text);
    let target = machine.folders.records.join("target");
    fs::rename(machine.record(link), &target).expect("a good record in another place");
    std::os::unix::fs::symlink(&target, machine.record(link)).expect("link");
    let folder = Uuid::now_v7();
    fs::create_dir(machine.record(folder)).expect("folder");
    let open = plant(&text);
    fs::set_permissions(machine.record(open), fs::Permissions::from_mode(0o666)).expect("mode");
    bad.extend([renamed, link, folder, open]);
    bad.sort();

    let rows = machine.rows();
    let mut found: Vec<_> = unreadable(&rows).into_iter().flatten().collect();
    found.sort();
    assert_eq!(found, bad);
    assert_eq!(jobs(&rows).len(), 1);
    assert_eq!(jobs(&rows)[0].record.id, good);
}

#[test]
fn a_second_name_for_a_file_is_refused() {
    let machine = Machine::new();
    let id = machine.queued(AfterRestart::None);
    let elsewhere = machine.folders.records.join("elsewhere");
    fs::hard_link(machine.record(id), elsewhere).expect("hard link");
    assert_eq!(unreadable(&machine.rows()), [Some(id)]);
}

#[test]
fn a_pipe_does_not_stop_the_reader() {
    let machine = Machine::new();
    let id = Uuid::now_v7();
    let made = std::process::Command::new("mkfifo")
        .args(["-m", "600"])
        .arg(machine.record(id))
        .status();
    assert!(made.expect("mkfifo").success());
    assert_eq!(unreadable(&machine.rows()), [Some(id)]);
}

#[test]
fn a_folder_of_the_wrong_user_or_behind_a_link_is_one_row() {
    let machine = Machine::new();
    machine.queued(AfterRestart::None);
    let mut wrong = source("drives");
    wrong.uid += 1;
    let rows = read(&machine.folders, &[wrong, source("drives")]);
    assert_eq!(unreadable(&rows), [None]);
    assert_eq!(jobs(&rows).len(), 1);

    let records = &machine.folders.records;
    std::os::unix::fs::symlink(records.join("drives"), records.join("backup")).expect("link");
    let rows = read(&machine.folders, &[source("backup")]);
    assert_eq!(unreadable(&rows), [None]);
}

#[test]
fn a_flooded_folder_is_cut_off() {
    let machine = Machine::new();
    for number in 0..1100 {
        fs::write(machine.folders.records.join(format!("drives/{number}")), "").expect("flood");
    }
    assert!(machine.rows().len() <= 1025);
}

#[test]
fn the_console_gets_these_members() {
    let machine = Machine::new();
    machine.queued(AfterRestart::Check);
    let rows = serde_json::to_value(machine.rows()).expect("json");
    let row = &rows[0];
    assert_eq!(row["row"], "job");
    assert_eq!(row["state"], "queued");
    assert_eq!(row["afterRestart"], "check");
    assert_eq!(row["canCancel"], true);
    assert_eq!(row["active"], true);
    assert!(row["progress"].is_null());
}
