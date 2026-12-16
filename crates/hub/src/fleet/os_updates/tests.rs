use super::{Error, OsUpdateAction, exchange};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _, duplex};

#[tokio::test]
async fn enrolled_update_frames_and_replies() {
    let revision = "ab".repeat(32);
    for (action, name) in [
        (None, "status"),
        (Some(OsUpdateAction::Check), "check"),
        (Some(OsUpdateAction::Download), "download"),
        (Some(OsUpdateAction::Activate), "activate"),
        (Some(OsUpdateAction::Rollback), "rollback"),
    ] {
        let (mut hub, mut node) = duplex(256);
        let review = action
            .is_some_and(OsUpdateAction::restarts)
            .then_some(revision.as_str());
        let expected = review.map_or_else(|| format!("{name}\n"), |r| format!("{name} {r}\n"));
        let (result, ()) = tokio::join!(exchange(&mut hub, action, review), async {
            node.write_all(super::CAPABILITIES).await.unwrap();
            let mut frame = vec![0; expected.len()];
            node.read_exact(&mut frame).await.unwrap();
            assert_eq!(frame, expected.as_bytes());
            node.write_all(br#"{"ok":true,"value":{"requested":true}}"#)
                .await
                .unwrap();
            node.shutdown().await.unwrap();
        });
        assert_eq!(result.unwrap()["requested"], true);
    }
}

#[tokio::test]
async fn rejected_or_interrupted_restarts_never_resend() {
    let revision = "ab".repeat(32);
    for (reply, changed) in [
        (r#"{"ok":false,"code":"REVIEW_CHANGED"}"#, true),
        ("", false),
    ] {
        let (mut hub, mut node) = duplex(256);
        let activate = Some(OsUpdateAction::Activate);
        assert!(matches!(
            exchange(&mut hub, activate, None).await,
            Err(Error::Invalid)
        ));
        node.write_all(super::CAPABILITIES).await.unwrap();
        node.write_all(reply.as_bytes()).await.unwrap();
        node.shutdown().await.unwrap();
        let result = exchange(&mut hub, activate, Some(&revision)).await;
        assert!(matches!(
            (changed, result),
            (true, Err(Error::ReviewChanged)) | (false, Err(Error::Interrupted))
        ));
        drop(hub);
        let mut sent = String::new();
        node.read_to_string(&mut sent).await.unwrap();
        assert_eq!(sent, format!("activate {revision}\n"));
    }
}

#[tokio::test]
async fn incompatible_channel_receives_no_action() {
    let (mut hub, mut node) = duplex(256);
    let mut incompatible = super::CAPABILITIES.to_vec();
    incompatible[13] = b'2';
    node.write_all(&incompatible).await.unwrap();
    assert!(matches!(
        exchange(&mut hub, Some(OsUpdateAction::Download), None).await,
        Err(Error::Unsupported)
    ));
    drop(hub);
    let mut sent = Vec::new();
    node.read_to_end(&mut sent).await.unwrap();
    assert_eq!(sent.len(), 0);
}
