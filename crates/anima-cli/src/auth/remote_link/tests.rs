use super::{Joining, RemoteLink, link_beside, runs};
use std::{
    fs,
    os::unix::{
        fs::{PermissionsExt as _, symlink},
        net::UnixListener,
    },
    path::Path,
};

#[test]
fn a_command_started_through_a_symbolic_link_finds_the_link_of_the_app() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    let (app, bin) = (root.join("app"), root.join("bin"));
    fs::create_dir(&app).unwrap();
    fs::create_dir(&bin).unwrap();
    fs::write(app.join("anima"), b"").unwrap();
    symlink(app.join("anima"), bin.join("anima")).unwrap();

    assert_eq!(link_beside(&bin.join("anima")), None);

    fs::write(app.join("anima-link"), b"").unwrap();
    assert_eq!(
        link_beside(&bin.join("anima")),
        Some(app.join("anima-link"))
    );
}

#[test]
fn a_link_that_stopped_does_not_run_although_its_socket_file_is_there() {
    let folder = tempfile::tempdir().unwrap();
    let socket = folder.path().join("link.sock");
    assert!(!runs(&socket));
    let link = UnixListener::bind(&socket).unwrap();
    assert!(runs(&socket));
    drop(link);
    assert!(socket.exists());
    assert!(!runs(&socket));
}

/// A link program that takes each invite, and makes one key in a folder: a hub refuses an old key.
const TAKES_INVITES: &str = r#"#!/bin/sh
echo "$1 $2" >> "$0.calls"
[ "$1" != join ] || { [ ! -e "$3" ] && mkdir -p "$3" && cat > "$3/invite"; }
"#;

fn link(folder: &Path) -> RemoteLink {
    let program = folder.join("anima-link");
    fs::write(&program, TAKES_INVITES).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    RemoteLink {
        dir: folder.join("hosted"),
        program,
        installed: false,
    }
}

fn joining<'a>(hub: Option<&'a str>, invite: Option<&'a str>, again: bool) -> Joining<'a> {
    Joining { invite, hub, again }
}

/// The invite that the state folder of the link joined with.
fn joined_with(link: &RemoteLink) -> String {
    let invite = fs::read_to_string(link.dir.join("state").join("invite")).unwrap();
    invite.trim().to_owned()
}

async fn refusal(link: &RemoteLink, joining: Joining<'_>) -> String {
    link.join(&joining).await.unwrap_err().to_string()
}

#[tokio::test]
async fn hm_t70_a_removed_computer_joins_again_and_a_moved_one_joins_its_new_hub_only_when_asked() {
    let folder = tempfile::tempdir().unwrap();
    let mut link = link(folder.path());
    let first = joining(Some("one"), Some("first"), false);
    assert!(link.join(&first).await.unwrap());
    // The hub still knows it: nothing to join.
    let known = joining(Some("one"), None, false);
    assert!(!link.join(&known).await.unwrap());

    link.installed = true;
    let calls = folder.path().join("anima-link.calls");
    for (hub, invite) in [("one", "second"), ("two", "third")] {
        let refused = refusal(&link, joining(Some(hub), Some(invite), false)).await;
        assert!(refused.contains("--move"), "{refused}");
        fs::remove_file(&calls).unwrap();
        let asked = joining(Some(hub), Some(invite), true);
        assert!(link.join(&asked).await.unwrap());
        assert_eq!(joined_with(&link), invite);
        // The link of before runs until the hub let the new key in.
        let made = fs::read_to_string(&calls).unwrap();
        assert_eq!(made, "join -state\nunit remove\n");
    }
}

#[tokio::test]
async fn hm_t70_a_refused_move_leaves_the_link_and_its_hub_as_they_were() {
    let folder = tempfile::tempdir().unwrap();
    let mut link = link(folder.path());
    let first = joining(Some("one"), Some("first"), false);
    assert!(link.join(&first).await.unwrap());

    link.installed = true;
    let refuses = "#!/bin/sh\necho \"$1 $2\" >> \"$0.refused\"\nexit 1\n";
    fs::write(&link.program, refuses).unwrap();
    refusal(&link, joining(Some("two"), Some("second"), true)).await;
    let calls = fs::read_to_string(folder.path().join("anima-link.refused")).unwrap();
    assert_eq!(calls, "join -state\n");
    assert_eq!(joined_with(&link), "first");
    let of_one = joining(Some("one"), None, false);
    assert!(!link.join(&of_one).await.unwrap());
}

#[tokio::test]
async fn hm_t70_a_name_that_another_computer_has_says_how_to_choose_one() {
    let folder = tempfile::tempdir().unwrap();
    let link = link(folder.path());
    let taken = async |hub, again| refusal(&link, joining(hub, None, again)).await;
    assert!(
        taken(Some("one"), false)
            .await
            .contains("sh -s -- --computer NAME")
    );
    assert!(taken(None, false).await.contains("Make a new command"));

    let first = joining(Some("one"), Some("first"), false);
    assert!(link.join(&first).await.unwrap());
    assert!(taken(Some("two"), true).await.contains("--computer NAME"));
}

#[tokio::test]
async fn hm_t70_an_install_code_joins_once_and_a_code_that_the_hub_refuses_says_so() {
    let folder = tempfile::tempdir().unwrap();
    let link = link(folder.path());
    let code = joining(None, Some("code"), false);
    assert!(link.join(&code).await.unwrap());
    // The same line again, after it stopped before the enrolment: its invite is not used twice.
    assert!(!link.join(&code).await.unwrap());
    // The computer is on the link: a code of its own name has no invite and joins nothing.
    assert!(!link.join(&joining(None, None, false)).await.unwrap());

    fs::write(&link.program, "#!/bin/sh\nexit 1\n").unwrap();
    let refused = refusal(&link, joining(None, Some("old"), true)).await;
    assert!(refused.contains("Make a new command"), "{refused}");
}

#[tokio::test]
async fn hm_t70_a_hub_that_gave_no_invite_is_not_kept_as_the_one_that_a_code_joined() {
    let folder = tempfile::tempdir().unwrap();
    let link = link(folder.path());
    let code = joining(None, Some("code"), false);
    assert!(link.join(&code).await.unwrap());
    for hub in ["another", "its-own"] {
        let approved = joining(Some(hub), None, false);
        assert!(!link.join(&approved).await.unwrap(), "{hub}");
    }
}
