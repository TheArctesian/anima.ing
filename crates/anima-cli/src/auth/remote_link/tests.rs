use super::{Access, RemoteLink, link_beside, runs};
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

/// A link program that takes each invite.
fn link(folder: &Path) -> RemoteLink {
    let program = folder.join("anima-link");
    fs::write(&program, "#!/bin/sh\ncat > \"$0.invite\"\n").unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    RemoteLink {
        dir: folder.join("hosted"),
        program,
        installed: false,
    }
}

fn access(hub: &str, invite: Option<&str>) -> Access {
    Access {
        invite: invite.map(str::to_owned),
        claim: "claim".to_owned(),
        hub: hub.to_owned(),
    }
}

#[tokio::test]
async fn hm_t70_a_removed_computer_joins_again_and_a_moved_one_joins_its_new_hub_only_when_asked() {
    let folder = tempfile::tempdir().unwrap();
    let link = link(folder.path());
    assert!(
        link.join(&access("one", Some("first")), false)
            .await
            .unwrap()
    );
    // The hub still knows it: nothing to join.
    assert!(!link.join(&access("one", None), false).await.unwrap());

    for next in [access("one", Some("second")), access("two", Some("third"))] {
        let refused = link.join(&next, false).await.unwrap_err().to_string();
        assert!(refused.contains("--move"), "{refused}");
        assert!(link.join(&next, true).await.unwrap());
        let taken = fs::read_to_string(folder.path().join("anima-link.invite")).unwrap();
        assert_eq!(Some(taken.trim()), next.invite.as_deref());
    }
}

#[tokio::test]
async fn hm_t70_a_name_that_another_computer_has_says_how_to_choose_one() {
    let folder = tempfile::tempdir().unwrap();
    let link = link(folder.path());
    let taken = link.join(&access("one", None), false).await.unwrap_err();
    assert!(
        taken.to_string().contains("sh -s -- --computer NAME"),
        "{taken}"
    );

    assert!(
        link.join(&access("one", Some("first")), false)
            .await
            .unwrap()
    );
    let taken = link.join(&access("two", None), true).await.unwrap_err();
    assert!(taken.to_string().contains("--computer NAME"), "{taken}");
}
