use std::os::unix::fs::PermissionsExt as _;

use super::*;

#[tokio::test(start_paused = true)]
async fn th263_a_sign_in_that_nobody_approves_ends_after_ten_minutes() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("copilot");
    std::fs::write(&path, "#!/bin/sh\nexec sleep 1000\n").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    let start = Start {
        program: Program::Copilot,
        with: SignInWith::GithubCopilot,
        path,
        env: Vec::new(),
        key: None,
        look_first: false,
    };
    let begun = tokio::time::Instant::now();
    let signing = Signing::start(start, || async { SignInPhase::SignedIn });
    while signing.open() {
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    assert_eq!(signing.row().phase, SignInPhase::Expired);
    assert!(begun.elapsed() >= Duration::from_secs(LONGEST_SIGN_IN));
}

#[test]
fn th263_an_end_is_the_last_word_of_a_sign_in() {
    let stand = Stand(Arc::new(Mutex::new(SignInPhase::Starting)));
    stand.is(SignInPhase::Cancelled);
    stand.is(SignInPhase::SignedIn);
    assert_eq!(stand.now(), SignInPhase::Cancelled);
}

#[test]
fn th263_a_cancel_after_the_last_step_began_does_not_say_cancelled() {
    let stand = Stand(Arc::new(Mutex::new(SignInPhase::Starting)));
    assert!(stand.checks());
    assert!(!stand.cancels());
    assert_eq!(stand.now(), SignInPhase::Checking);

    let early = Stand(Arc::new(Mutex::new(SignInPhase::Starting)));
    assert!(early.cancels());
    assert!(!early.checks(), "a key does not go after a cancel");
}
