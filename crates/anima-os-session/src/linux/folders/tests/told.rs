//! The words of each refusal fit what the person asked for and what can be done next.
use super::*;

const LATE: &str =
    "This takes longer than expected and may still finish. Look at the list before you try again.";

const BUSY: &str = "The folder service does not answer yet. It may still be busy with a change. Try again in a moment.";

async fn words(operation: &str, args: Value, code: &str) -> String {
    let error = ask(&Fake::refuses(code), operation, args).await;
    error.expect_err(code).to_string()
}

#[tokio::test]
async fn a_refusal_says_what_can_be_done_next() {
    let erase = || of(json!({"confirm":"Films","confirmed":true}));
    let new = || json!({"name":"Films","limitBytes":5});
    for (operation, args, code, told) in [
        (
            "folder-undelete",
            of(json!({})),
            "erase_began",
            "Part of this folder is erased already, so it cannot be put back.",
        ),
        (
            "folder-undelete",
            of(json!({})),
            "name_taken",
            "Another folder has this name now. Rename that one first.",
        ),
        (
            "folder-create",
            new(),
            "name_taken",
            "Something else already has this name. Choose another name.",
        ),
        (
            "folder-purge",
            erase(),
            "unfinished",
            "Part of it is erased. Choose Erase now again to go on.",
        ),
        (
            "folder-file-remove",
            of(json!({"path":"a","kind":"folder","confirm":"a","confirmed":true})),
            "unfinished",
            "Part of it is erased. Remove it again to go on.",
        ),
        (
            "folder-set-limit",
            of(json!({"limitBytes":7})),
            "limit_below_use",
            "The folder already holds more than this limit.",
        ),
        (
            "folder-create",
            new(),
            "not_running",
            "The folder service does not answer. Try again in a moment.",
        ),
    ] {
        assert_eq!(words(operation, args, code).await, told, "{operation}");
    }
}

#[tokio::test]
async fn what_there_is_too_much_of_is_named() {
    for (operation, args, told) in [
        (
            "folder-create",
            json!({"name":"Films","limitBytes":5}),
            "There are too many folders already. Erase one in Removed first.",
        ),
        (
            "folder-point-restore",
            of(json!({"point":POINT,"name":"a"})),
            "There are too many folders already. Erase one in Removed first.",
        ),
        (
            "folder-point-add",
            of(json!({})),
            "There are too many restore points already. Remove one first.",
        ),
        (
            "folder-files",
            of(json!({"path":""})),
            "This folder holds too many files to show here.",
        ),
        (
            "folder-make-directory",
            of(json!({"path":"a"})),
            "There are too many already.",
        ),
    ] {
        assert_eq!(
            words(operation, args, "too_many").await,
            told,
            "{operation}"
        );
    }
}

#[tokio::test]
async fn too_little_space_has_a_next_step_and_costs_no_old_restore_point() {
    for (operation, args, kept) in [
        ("folder-create", json!({"name":"a","limitBytes":5}), true),
        ("folder-point-add", of(json!({})), true),
        (
            "folder-point-restore",
            of(json!({"point":POINT,"name":"a"})),
            true,
        ),
        ("folder-set-limit", of(json!({"limitBytes":7})), false),
        ("folder-undelete", of(json!({})), false),
    ] {
        let told = words(operation, args, "no_space").await;
        assert!(told.contains("erase "), "{operation}: {told}");
        assert_eq!(told.contains("The server removes no "), kept, "{operation}");
    }
}

#[tokio::test(start_paused = true)]
async fn a_change_that_is_late_may_still_finish_and_a_read_may_wait_for_one() {
    let fake = Fake::new("exec sleep 5");
    let erase = || of(json!({"confirm":"Films","confirmed":true}));
    for (operation, args, told) in [
        ("folder-files", of(json!({"path":""})), BUSY),
        ("folder-details", of(json!({})), BUSY),
        ("folder-create", json!({"name":"a","limitBytes":5}), LATE),
        ("folder-purge", erase(), LATE),
    ] {
        let error = ask(&fake, operation, args).await.expect_err(operation);
        assert_eq!(error.to_string(), told, "{operation}");
    }
}

#[tokio::test]
async fn a_removed_folder_says_if_its_erase_began() {
    for (removed, passed) in [
        (
            json!({"at":7,"eraseBegan":true}),
            json!({"at":7,"eraseBegan":true}),
        ),
        (json!({"at":7}), json!({"at":7,"eraseBegan":null})),
        (Value::Null, Value::Null),
    ] {
        let fake = Fake::done(&json!({"removed":removed,"points":[]}));
        let answer = ask(&fake, "folder-details", of(json!({}))).await;
        assert_eq!(answer.expect("details")["folder"]["removed"], passed);
    }
}

#[tokio::test]
async fn the_list_is_complete_or_says_why_it_is_not_there() {
    let daily = json!({"lastAt":7,"missed":{"code":"a later one","at":null},"removedForSpace":2,"removedForSpaceAt":7});
    let room = json!({"state":"a later one","since":null,"freeBytes":null,"lowBelowBytes":5,"enoughAboveBytes":6});
    let rows = json!([{"id":"a","lastPointAt":7,"removed":null,"daily":daily},{"id":"b","removed":{"at":1}}]);
    let fake = Fake::done(&json!({"folders":rows,"room":room,"changeSeconds":0}));
    let all = list(&fake.owner(&INSTALLED)).await.expect("list");
    assert_eq!(all["room"], room);
    assert_eq!(all["changeSeconds"], json!(0));
    let removed = json!({"at":1,"eraseBegan":null});
    assert_eq!(
        all["folders"],
        json!([rows[0], {"id":"b","lastPointAt":null,"removed":removed}])
    );
    let unavailable = "The shared folders are unavailable.";
    for (fake, told) in [
        (Fake::absent(), INSTALLED.absent),
        (
            Fake::refuses("not_running"),
            "The folder service does not answer. Try again in a moment.",
        ),
        (Fake::new("echo no JSON"), unavailable),
    ] {
        let error = list(&fake.owner(&INSTALLED)).await.expect_err(told);
        assert_eq!(error.to_string(), told);
    }
    let odd = Fake::says(&json!({"version":1,"ok":false,"data":{"folders":[]}}));
    assert!(list(&odd.owner(&INSTALLED)).await.is_err());
    let odd = Fake::done(&json!({"folders":{}}));
    assert!(list(&odd.owner(&INSTALLED)).await.is_err());
}

#[tokio::test(start_paused = true)]
async fn a_list_that_is_late_may_wait_for_a_change() {
    let fake = Fake::new("exec sleep 5");
    let start = tokio::time::Instant::now();
    let error = list(&fake.owner(&INSTALLED)).await.expect_err("late");
    assert_eq!(error.to_string(), BUSY);
    assert_eq!(start.elapsed().as_secs(), 10);
}
