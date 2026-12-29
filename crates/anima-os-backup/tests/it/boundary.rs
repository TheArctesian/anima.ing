//! What each request asks of restic, and what it makes of the answer.
use std::{fs, os::unix::fs::PermissionsExt as _, time::Duration};

use anima_os_backup::{
    Copied, CopySource, Drive, Failure, LeftOut, Location, Manifest, Part, Progress, Reason,
};

use crate::fake::{COPY, Fake, copy_id, manifest};

const STORED: &str = r#"
echo '{"message_type":"status","percent_done":0}'
echo '{"message_type":"status","percent_done":0.5,"total_files":4,"files_done":2,"total_bytes":200,"bytes_done":100}'
echo '{"message_type":"a_later_kind","text":"new"}'
echo '{"message_type":"summary","files_new":4,"data_added":300,"data_added_packed":90,"total_files_processed":4,"total_bytes_processed":200,"total_duration":1.5,"snapshot_id":"5a7fc3a1d2e4b6980716253443526170fedcba98765432100123456789abcdef"}'
"#;

fn copy(fake: &Fake, progress: &mut dyn FnMut(Progress)) -> Result<Copied, Failure> {
    copy_with(fake, &manifest("app:photos"), progress)
}

fn copy_with(
    fake: &Fake,
    manifest: &Manifest,
    progress: &mut dyn FnMut(Progress),
) -> Result<Copied, Failure> {
    let source = CopySource {
        manifest,
        manifest_file: &fake.path("manifest.json"),
        server: "attic",
        paths: &[fake.path("source")],
        limit: Duration::from_secs(60),
    };
    fake.repository().copy(&source, progress)
}

#[test]
fn a_copy_reports_progress_and_what_it_stored() {
    let fake = Fake::new(STORED);
    let mut steps = Vec::new();
    let copied = copy(&fake, &mut |step| steps.push(step)).unwrap();
    assert_eq!(copied.copy, copy_id());
    assert_eq!((copied.files, copied.bytes, copied.added), (4, 200, 90));
    assert!(copied.complete);
    let unknown = Progress {
        done: 0,
        total: None,
    };
    let half = Progress {
        done: 100,
        total: Some(200),
    };
    assert_eq!(steps, [unknown, half]);
    assert_eq!(
        fake.arguments(),
        format!(
            "--json\nbackup\n--tag\napp:photos\n--host\nattic\n--\n{}\n{}\n",
            fake.path("manifest.json").display(),
            fake.path("source").display()
        )
    );
}

#[test]
fn a_copy_with_unreadable_files_is_stored_and_not_complete() {
    let unreadable = r#"echo '{"message_type":"error","error":{"message":"permission denied"},"during":"archival","item":"/private/letter.txt"}' >&2"#;
    let fake = Fake::new(&format!("{unreadable}\n{STORED}\nexit 3"));
    let copied = copy(&fake, &mut |_| ()).unwrap();
    assert!(!copied.complete);
    assert_eq!(copied.unreadable, 1);

    // For a path that is missing, restic 0.20.0 writes plain text and counts no error.
    let missing = Fake::new(&format!(
        "echo '/run/source does not exist, skipping' >&2\n{STORED}\nexit 3"
    ));
    let copied = copy(&missing, &mut |_| ()).unwrap();
    assert!(!copied.complete);

    let unsaid = Fake::new(&format!("{unreadable}\n{STORED}"));
    assert!(!copy(&unsaid, &mut |_| ()).unwrap().complete);

    // Status 1 stores nothing, also when a summary was written.
    let failed = Fake::new(&format!("{STORED}\nexit 1"));
    let failure = copy(&failed, &mut |_| ()).unwrap_err();
    assert_eq!(failure.reason, Reason::Internal);
}

#[test]
fn each_documented_status_reaches_the_caller() {
    for (status, reason) in [
        (1, Reason::Internal),
        (10, Reason::NeedsPerson),
        (11, Reason::Busy),
        (12, Reason::KeyRefused),
        (130, Reason::Cancelled),
    ] {
        let fake = Fake::new(&format!(
            r#"echo '{{"message_type":"exit_error","code":{status},"message":"Fatal"}}' >&2; exit {status}"#
        ));
        let failure = fake.repository().copies(None).unwrap_err();
        assert_eq!(failure.reason, reason, "status {status}");
    }
    let full = Fake::new("echo 'write: No space left on device' >&2; exit 1");
    let failure = copy(&full, &mut |_| ()).unwrap_err();
    assert_eq!(failure.reason, Reason::NoSpace);
}

#[test]
fn a_success_without_the_expected_answer_is_a_failure() {
    let fake = Fake::new("echo done");
    assert_eq!(
        copy(&fake, &mut |_| ()).unwrap_err().reason,
        Reason::Internal
    );
    assert!(fake.repository().create().is_err());
    assert!(fake.repository().copies(None).is_err());
    assert!(fake.repository().check((1, 12)).is_err());
}

#[test]
fn only_create_makes_a_repository_and_only_at_an_empty_place() {
    let made = format!(
        r#"echo '{{"message_type":"initialized","id":"{COPY}","repository":"/x"}}'; exit 0"#
    );
    let fake = Fake::new(&made);
    assert_eq!(fake.repository().create().unwrap(), COPY);

    fs::write(fake.path("place/photo.jpg"), "x").unwrap();
    let failure = fake.repository().create().unwrap_err();
    assert_eq!(failure.reason, Reason::BadRequest);
    assert_eq!(fake.arguments().matches("init").count(), 1);

    let empty = Fake::new("exit 10");
    let failure = copy(&empty, &mut |_| ()).unwrap_err();
    assert_eq!(failure.reason, Reason::NeedsPerson);
    assert!(!empty.arguments().contains("init"));
}

#[test]
fn an_absent_place_or_an_open_key_file_never_starts_restic() {
    let mut fake = Fake::new(STORED);
    fs::set_permissions(fake.path("password"), fs::Permissions::from_mode(0o640)).unwrap();
    assert!(copy(&fake, &mut |_| ()).is_err());

    fs::set_permissions(fake.path("password"), fs::Permissions::from_mode(0o600)).unwrap();
    fs::remove_dir(fake.path("place")).unwrap();
    let failure = copy(&fake, &mut |_| ()).unwrap_err();
    assert_eq!(failure.reason, Reason::TargetAway);

    fake.place.location = Location::Folder {
        folder: fake.path("drive/copies"),
        drive: Drive::AnyOnPurpose,
    };
    let failure = fake.repository().create().unwrap_err();
    assert_eq!(failure.reason, Reason::TargetAway);
    assert_eq!(fake.arguments(), "");
}

#[test]
fn copies_are_listed_oldest_first() {
    let fake = Fake::new(&format!(
        r#"echo '[{{"time":"2026-06-11T03:00:00.5Z","tree":"t","paths":["/a"],"tags":["app:photos"],"id":"{COPY}","short_id":"5a7fc3a1"}},{{"time":"2026-06-11T04:00:00+02:00","paths":["/a"],"id":"{COPY}"}}]'"#
    ));
    let thing = "app:photos".parse().unwrap();
    let copies = fake.repository().copies(Some(&thing)).unwrap();
    assert_eq!(copies.len(), 2);
    assert!(copies[0].at < copies[1].at);
    assert_eq!(copies[1].tags, ["app:photos"]);
    assert_eq!(
        fake.arguments(),
        "--json\n--no-lock\nsnapshots\n--tag\napp:photos\n"
    );
}

#[test]
fn a_folder_of_a_copy_is_listed_in_pages() {
    let fake = Fake::new(
        r#"
echo '{"message_type":"snapshot","struct_type":"snapshot","id":"x"}'
echo '{"message_type":"node","struct_type":"node","name":"a","type":"dir","path":"/a"}'
i=0
while [ $i -lt 1001 ]; do
  echo "{\"message_type\":\"node\",\"struct_type\":\"node\",\"name\":\"$i\",\"type\":\"file\",\"path\":\"/a/$i\",\"size\":7}"
  i=$((i+1))
done"#,
    );
    let copy = copy_id();
    let first = fake.repository().files((&copy, "/a"), 0).unwrap();
    assert_eq!((first.entries.len(), first.more), (1000, true));
    let entry = &first.entries[0];
    assert_eq!((&*entry.name, &*entry.kind, entry.size), ("0", "file", 7));
    let last = fake.repository().files((&copy, "/a"), 1000).unwrap();
    assert_eq!((last.entries.len(), last.more), (1, false));
}

#[test]
fn a_check_reads_a_part_back_and_reports_damage() {
    let good = Fake::new(r#"echo '{"message_type":"summary","num_errors":0}'"#);
    good.repository().check((3, 12)).unwrap();
    assert_eq!(good.arguments(), "--json\ncheck\n--read-data-subset=3/12\n");
    assert!(good.repository().check((13, 12)).is_err());

    let bad = Fake::new(
        r#"echo '{"message_type":"error","message":"pack is damaged"}' >&2
echo '{"message_type":"summary","num_errors":1,"broken_packs":null,"suggest_repair_index":false,"suggest_prune":false}'
exit 1"#,
    );
    let failure = bad.repository().check((1, 12)).unwrap_err();
    assert_eq!(failure.reason, Reason::CheckFailed);
}

/// Seen with restic 0.20.0: a repository in use is a summary with one error, and status 11.
#[test]
fn a_repository_in_use_is_not_called_damaged() {
    let busy = r#"
if [ "$2" = unlock ]; then echo > "$here/unlocked"; exit 0; fi
if [ -e "$here/unlocked" ] && [ -e "$here/stale" ]; then
  echo '{"message_type":"summary","num_errors":0,"broken_packs":null}'; exit 0
fi
echo '{"message_type":"summary","num_errors":1,"broken_packs":null}'
exit 11"#;
    let live = Fake::new(busy);
    let failure = live.repository().check((1, 12)).unwrap_err();
    assert_eq!(failure.reason, Reason::Busy);
    let stale = Fake::new(busy);
    fs::write(stale.path("stale"), "").unwrap();
    stale.repository().check((1, 12)).unwrap();
}

#[test]
fn a_part_that_failed_before_the_copy_makes_it_incomplete() {
    let part = Part {
        name: "files".into(),
        bytes: 1,
    };
    let gap = |intended| LeftOut {
        name: "database".into(),
        why: "the dump failed".into(),
        intended,
    };
    let fake = Fake::new(STORED);
    for intended in [true, false] {
        let thing = "app:photos".parse().unwrap();
        let manifest = Manifest::new(thing, vec![part.clone()], vec![gap(intended)]);
        let copied = copy_with(&fake, &manifest, &mut |_| ()).unwrap();
        assert_eq!(copied.complete, intended);
        let written = fs::read_to_string(fake.path("manifest.json")).unwrap();
        assert!(written.contains("the dump failed"));
    }
}

/// restic 0.18 answers status 0 for a path that is missing.
#[test]
fn a_part_that_is_missing_stops_the_copy_before_restic_starts() {
    let fake = Fake::new(STORED);
    fs::remove_dir(fake.path("source")).unwrap();
    let failure = copy(&fake, &mut |_| ()).unwrap_err();
    assert_eq!(failure.reason, Reason::Incomplete);
    assert_eq!(fake.arguments(), "");
}
