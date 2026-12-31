use super::*;
use crate::hub::answer::Cause;

fn team() -> TeamId {
    TeamId::parse("ABCDE12345").expect("a team")
}

#[cfg(target_os = "macos")]
#[test]
fn signature_output_captures_more_than_a_pipe_can_hold() {
    let mut command = Command::new("/usr/bin/awk");
    command.args([r#"BEGIN { text = "line\n"; for (i = 0; i < 16; i++) text = text text; printf "%s", text > "/dev/stderr" }"#]);
    let (status, output) = signature_output(&mut command).expect("capture completes");
    assert!(status.success());
    assert_eq!(output, "line\n".repeat(65536));
}

#[cfg(target_os = "macos")]
#[test]
fn a_daemon_with_no_developer_id_knows_itself_without_codesign() {
    assert!(runs_with_no_developer_id());
    assert_eq!(own_program().expect("a program"), Program::OfTheUser);
}

/// The copy of this test program that the next test starts: the file of a process can only be
/// replaced from a process of its own.
#[cfg(target_os = "macos")]
#[test]
#[ignore = "started by a_daemon_whose_file_was_replaced_is_not_taken_for_an_unsigned_one"]
fn replaced_copy() {
    let Some(other) = std::env::var_os("ANIMA_TEST_REPLACEMENT") else {
        return;
    };
    let me = i32::try_from(std::process::id()).expect("a process number");
    assert!(runs_with_no_developer_id(), "before the replacement");
    assert!(satisfies(me, "! anchor apple generic"), "a peer before");
    std::fs::rename(other, std::env::current_exe().expect("a path")).expect("replaced");
    assert!(!runs_with_no_developer_id(), "after the replacement");
    assert!(!satisfies(me, "! anchor apple generic"), "a peer after");
    assert!(matches!(own_program(), Err(PeerError::OwnSignature)));
}

#[cfg(target_os = "macos")]
#[test]
fn a_daemon_whose_file_was_replaced_is_not_taken_for_an_unsigned_one() {
    let folder = tempfile::tempdir().expect("a folder");
    let program = folder.path().join("running");
    let other = folder.path().join("other");
    for copy in [&program, &other] {
        std::fs::copy(std::env::current_exe().expect("a path"), copy).expect("copied");
    }
    let signed = Command::new(CODESIGN)
        .args(["--force", "--sign", "-", "--identifier", "anima-other"])
        .arg(&other)
        .status()
        .expect("codesign starts");
    assert!(signed.success());
    let output = Command::new(&program)
        .args(["--ignored", "--exact"])
        .arg("hub::peer::signature::tests::replaced_copy")
        .env("ANIMA_TEST_REPLACEMENT", &other)
        .output()
        .expect("the copy starts");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{text}");
    assert!(text.contains("1 passed"), "{text}");
}

#[cfg(target_os = "macos")]
#[test]
fn a_running_program_passes_only_the_requirement_of_its_own_signature() {
    let mut other = Command::new("/bin/sleep").arg("60").spawn().expect("sleep");
    let process = i32::try_from(other.id()).expect("a process number");
    let own = satisfies(process, "identifier \"com.apple.sleep\" and anchor apple");
    let different = satisfies(process, "identifier \"anima-link\" and anchor apple");
    let release = satisfies(process, &link_requirement(LINK, &team()));
    let unread = satisfies(process, "not a requirement");
    other.kill().expect("killed");
    other.wait().expect("ended");
    assert!(own);
    assert!(!different && !release && !unread);
    assert!(!satisfies(process, "anchor apple"), "an ended process");
    assert!(!satisfies(0, "anchor apple") && !satisfies(-1, "anchor apple"));
}

#[tokio::test]
async fn a_check_with_no_answer_in_time_admits_nothing_and_keeps_its_place_until_it_ends() {
    static ONE: Semaphore = Semaphore::const_new(1);
    let soon = Duration::from_millis(50);
    let (end, ended) = std::sync::mpsc::channel::<()>();
    let stuck = answered(soon, &ONE, move || ended.recv().is_ok()).await;
    let error = stuck.expect_err("no answer in time");
    assert!(matches!(error, PeerError::SignatureTimeout));
    assert_eq!(Cause::from(error), Cause::LinkUnchecked);

    let waiting = answered(soon, &ONE, || panic!("a check with no place ran")).await;
    assert!(matches!(waiting, Err(PeerError::SignatureTimeout)));

    end.send(()).expect("the first check still waits");
    let long = Duration::from_secs(10);
    assert!(answered(long, &ONE, || true).await.expect("an answer"));
    assert!(!answered(long, &ONE, || false).await.expect("an answer"));
}

#[tokio::test]
async fn a_check_that_breaks_admits_nothing_and_gives_its_place_back() {
    static ONE: Semaphore = Semaphore::const_new(1);
    let long = Duration::from_secs(10);
    let broken = answered(long, &ONE, || panic!("the check broke")).await;
    assert!(matches!(broken, Err(PeerError::Io(_))));
    assert!(answered(long, &ONE, || true).await.expect("an answer"));
}

#[test]
fn only_the_form_of_a_team_id_goes_into_a_requirement() {
    assert!(TeamId::parse("ABCDE12345").is_some());
    for bad in ["abcde12345", "ABCDE1234", "ABCDE123456", "ABCDE\"1234", ""] {
        assert_eq!(TeamId::parse(bad), None, "{bad}");
    }
}

#[test]
fn what_the_daemon_shows_of_itself_names_the_program_to_expect_or_nothing() {
    let signed = "Executable=/x\nIdentifier=anima-daemon\nTeamIdentifier=ABCDE12345\n";
    assert_eq!(shown_program(true, signed), Some(Program::SignedBy(team())));
    let ad_hoc = "Identifier=anima_daemon-55\nSignature=adhoc\nTeamIdentifier=not set\n";
    assert_eq!(shown_program(true, ad_hoc), Some(Program::OfTheUser));
    assert_eq!(
        shown_program(false, "1234: code object is not signed at all\n"),
        Some(Program::OfTheUser)
    );
    assert_eq!(shown_program(false, "codesign: no such process\n"), None);
    assert_eq!(shown_program(true, "Identifier=x\n"), None);
    assert_eq!(shown_program(true, "TeamIdentifier=bad\"team\n"), None);
}

#[test]
fn a_daemon_that_shows_no_signature_must_run_with_no_apple_anchor() {
    assert_eq!(
        own_requirement(&Program::OfTheUser),
        "! anchor apple generic"
    );
    assert_eq!(
        own_requirement(&Program::SignedBy(team())),
        team().requirement()
    );
}

#[test]
fn only_the_identifier_of_the_program_is_accepted_and_goes_into_the_requirement() {
    let shown = |id: &str| format!("Executable=/x\nIdentifier={id}\nTeamIdentifier=ABCDE12345\n");
    assert_eq!(
        named_identifier(&shown("anima-daemon"), "anima-daemon"),
        Some("anima-daemon")
    );
    assert_eq!(
        named_identifier(&shown("anima-daemon-5555494489debf33"), "anima-daemon"),
        Some("anima-daemon-5555494489debf33")
    );
    for other in [
        "anima-link",
        "anima-daemons",
        "anima-daemon-",
        "anima-daemon-xyz",
        "anima-daemon\" or anchor apple",
    ] {
        assert_eq!(
            named_identifier(&shown(other), "anima-daemon"),
            None,
            "{other}"
        );
    }
    assert_eq!(
        named_identifier("TeamIdentifier=ABCDE12345\n", "anima-daemon"),
        None
    );
    assert!(link_requirement(LINK, &team()).starts_with("identifier \"anima-link\" and "));
}
