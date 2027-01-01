use super::*;

const SHOW: &str = "Label: 'ANIMA_OS'  uuid: 11111111-1111-4111-8111-111111111111
\tTotal devices 2 FS bytes used 1638400
\tdevid    1 size 41871736832 used 2155872256 path /dev/vda2
\tdevid    2 size 0 used 0 path /dev/vdb2 MISSING

";

#[test]
fn a_member_that_cannot_be_opened_is_listed_without_a_path() {
    let (uuid, members) = listing(SHOW).expect("a listing");
    assert_eq!(uuid.to_string(), "11111111-1111-4111-8111-111111111111");
    assert_eq!(members[0].path.as_deref(), Some("/dev/vda2"));
    assert_eq!(members[0].bytes, 41_871_736_832);
    assert_eq!((members[1].devid, &members[1].path), (2, &None));
    // A drive that was absent at the mount never had a name.
    let nameless = SHOW.replace("path /dev/vdb2 MISSING", "path  MISSING");
    assert_eq!(listing(&nameless).expect("a listing").1[1].path, None);
}

#[test]
fn a_replace_at_work_lists_its_target_as_number_zero() {
    let text = SHOW.replace("devid    2 size 0", "devid    0 size 5");
    assert_eq!(listing(&text).expect("a listing").1[1].devid, 0);
    for damaged in ["", "Label: none", &SHOW.replace("size 0", "size ?")] {
        assert_eq!(listing(damaged), None);
    }
}

fn usage(groups: &[(&str, u64)]) -> String {
    let lines: Vec<_> = groups
        .iter()
        .map(|(name, used)| format!("{name}: Size:999, Used:{used} (1.00%)\n   /dev/vda2\t999\n"))
        .collect();
    format!("Overall:\n    Used:\t\t 5000\n\n{}", lines.join("\n"))
}

#[test]
fn one_chunk_with_one_drive_means_that_not_everything_is_mirrored() {
    let all = [
        ("Data,RAID1", 100),
        ("Metadata,RAID1", 20),
        ("System,RAID1", 1),
    ];
    let whole = Chunks {
        used: 121,
        mirrored: true,
    };
    assert_eq!(chunks(&usage(&all)), Some(whole));
    for left in ["Data,single", "Metadata,DUP", "System,DUP", "Data,RAID1C3"] {
        let mixed = [all.as_slice(), &[(left, 0)]].concat();
        assert!(!chunks(&usage(&mixed)).expect("chunks").mirrored, "{left}");
    }
    assert_eq!(chunks("Overall:\n"), None);
}

#[test]
fn a_balance_is_running_paused_or_absent_and_never_guessed() {
    let none = "No balance found on '/persist'\n";
    let running = "Balance on '/persist' is running\n3 out of about 10 chunks balanced (4 considered),  70% left\n";
    let paused = "Balance on '/persist' is paused\n3 out of about 10 chunks balanced (4 considered),  70% left\n";
    let stopping = "Balance on '/persist' is running, cancel requested\n0 out of about 0 chunks balanced (0 considered), -nan% left\n";
    assert_eq!(balance(none), Some(Balance::None));
    assert_eq!(balance(running), Some(Balance::Running(30)));
    assert_eq!(balance(paused), Some(Balance::Paused));
    assert_eq!(balance(stopping), Some(Balance::Running(0)));
    for unknown in ["", "ERROR: not a btrfs filesystem"] {
        assert_eq!(balance(unknown), None);
    }
}

#[test]
fn each_state_of_a_replace_is_told_apart() {
    for (text, state) in [
        ("Never started\n", Replace::Never),
        (
            "41.7% done, 0 write errs, 0 uncorr. read errs\n",
            Replace::Running(41),
        ),
        (
            "Started on  1.Jan 10:00:00, finished on  1.Jan 11:00:00, 0 write errs, 0 uncorr. read errs\n",
            Replace::Finished,
        ),
        (
            "Started on  1.Jan 10:00:00, canceled on  1.Jan 11:00:00 at 12.0%, 0 write errs, 0 uncorr. read errs\n",
            Replace::Cancelled,
        ),
        (
            "Started on  1.Jan 10:00:00, suspended on  1.Jan 11:00:00 at 12.0%, 0 write errs, 0 uncorr. read errs\n",
            Replace::Suspended,
        ),
    ] {
        assert_eq!(replace(text), Some(state));
    }
    assert_eq!(replace("ERROR: no"), None);
}

const SCRUB: &str = "scrub done for 11111111-1111-4111-8111-111111111111
Scrub started:    Fri Jan  1 10:00:00 2027
Status:           finished
Duration:         0:00:01
\tdata_extents_scrubbed: 10
\tcsum_errors: 4
\tsuper_errors: 0
\tuncorrectable_errors: 0
\tunverified_errors: 0
\tcorrected_errors: 4
";

#[test]
fn a_scrub_counts_only_when_it_finished() {
    let found = |corrected, uncorrectable| {
        Some(Scrubbed {
            corrected,
            uncorrectable,
        })
    };
    assert_eq!(scrubbed(SCRUB), found(4, 0));
    let damaged = SCRUB.replace("uncorrectable_errors: 0", "uncorrectable_errors: 2");
    assert_eq!(scrubbed(&damaged), found(4, 2));
    for stopped in ["aborted", "interrupted", "running"] {
        assert_eq!(scrubbed(&SCRUB.replace("finished", stopped)), None);
    }
    assert_eq!(scrubbed("Status: finished\n"), None);
}

#[test]
fn the_progress_of_a_scrub_is_shown_only_while_it_runs() {
    let text = "UUID: 1\nStatus:           running\nBytes scrubbed:   10.00GiB  (41.50%)\n";
    assert_eq!(scrub_progress(text), Some(41));
    assert_eq!(scrub_progress(&text.replace("running", "finished")), None);
}

#[test]
fn the_generation_is_not_one_of_the_others_in_the_superblock() {
    let text = "chunk_root_generation\t7\ngeneration\t\t1600\ncache_generation\t9\n";
    assert_eq!(generation(text), Some(1600));
    assert_eq!(generation("chunk_root_generation\t7\n"), None);
}
