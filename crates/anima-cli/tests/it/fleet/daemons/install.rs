//! HM-T70: a pasted install code adds this computer, with no sign-in and no approval. The hub and
//! `anima` are real enough to refuse; the link and the daemon are stand-ins that record their calls.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use serde_json::json;

use crate::kit::{
    Anima, Outcome,
    fake_hub::{FakeHub, data},
};

const CLAIM: &str = "Y2xhaW0tb2YtdGhlLWluc3RhbGwtdGVzdA";
const INVITE: &str = "anima-invite.1.Y29kZQ.hub";
const ENROLMENT: &str = "enrol-code-5d1e0b";

const LINK: &str = r#"#!/bin/sh
echo "link${ANIMA_INSTALL_CODE:+ with the code} $1 $2" >> "$HOME/calls"
case "$1 $2" in
    "join -state") mkdir -p "$3"; cat > "$HOME/invite" ;;
    "unit show") echo '{"installed":false}' ;;
esac
"#;
const DAEMON: &str = r#"#!/bin/sh
echo "daemon${ANIMA_INSTALL_CODE:+ with the code} $1" >> "$HOME/calls"
[ "$1" != enrol ] || cat > "$HOME/enrolment"
"#;

/// The programs of the release bundle in one folder, as the setup script puts them.
fn bundle(folder: &Path) -> String {
    let bin = folder.join("bin");
    fs::create_dir(&bin).unwrap();
    let anima = bin.join("anima");
    fs::hard_link(env!("CARGO_BIN_EXE_anima"), &anima)
        .or_else(|_| fs::copy(env!("CARGO_BIN_EXE_anima"), &anima).map(drop))
        .unwrap();
    // A Linux computer is asked for its user services first.
    for (name, text) in [
        ("anima-link", LINK),
        ("anima-daemon", DAEMON),
        ("systemctl", "#!/bin/sh\n"),
    ] {
        fs::write(bin.join(name), text).unwrap();
        fs::set_permissions(bin.join(name), fs::Permissions::from_mode(0o755)).unwrap();
    }
    bin.to_str().unwrap().to_owned()
}

async fn install(anima: Anima, code: &str) -> (Anima, Outcome) {
    let bin = bundle(anima.home());
    let anima = anima
        .with("PATH", &format!("{bin}:/usr/bin:/bin"))
        .with("ANIMA_INSTALL_CODE", code);
    let program = format!("{bin}/anima");
    let run = anima
        .run_program(&program, &["daemon", "install"], "")
        .await;
    (anima, run)
}

#[tokio::test]
async fn hm_t70_a_pasted_code_adds_this_computer_and_no_other_program_sees_it() {
    let anima = Anima::new();
    let hub = FakeHub::at_socket(&anima.config_dir().join("hosted"));
    hub.answer(
        "LocalComputerEnrolment",
        data(json!({ "claimComputerEnrolment": { "code": ENROLMENT } })),
    );
    let (anima, run) = install(anima, &format!("anima-install.1.{CLAIM}.{INVITE}")).await;
    run.succeeds();

    let kept = |name: &str| fs::read_to_string(anima.home().join(name)).unwrap();
    assert_eq!(kept("invite").trim(), INVITE);
    assert_eq!(kept("enrolment").trim(), ENROLMENT);
    let calls = kept("calls");
    assert!(calls.ends_with("daemon enrol\ndaemon install\n"), "{calls}");
    assert!(!calls.contains("with the code"), "{calls}");

    let seen = hub.seen();
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert_eq!(seen[0].variables["claim"], CLAIM);
    assert_eq!(seen[0].authorization, None, "nobody signed in here");
    for shown in [&run.stdout, &run.stderr] {
        assert!(
            !shown.contains(CLAIM) && !shown.contains(ENROLMENT),
            "{shown}"
        );
    }
}

#[tokio::test]
async fn hm_t70_a_text_that_is_not_an_install_code_joins_nothing() {
    let (anima, run) = install(Anima::new(), INVITE).await;
    run.exits(2).says("Copy the whole command from Anima");
    let calls = fs::read_to_string(anima.home().join("calls")).unwrap();
    assert_eq!(calls, "daemon hub\n");
}
