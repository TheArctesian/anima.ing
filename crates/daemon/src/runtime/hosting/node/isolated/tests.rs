use super::*;

#[test]
fn h347_only_distinct_non_root_accounts_and_a_valid_link_identity() {
    for bad in ["0:10", "10:0", "42:42", "1:2:3", "alice:42", ""] {
        assert!(Users::parse(bad).is_none());
    }
    let users = Users::parse("1000:974\n").unwrap();
    assert_eq!((users.owner, users.worker), (1000, 974));
    assert!(transport("../../other").is_none());
    assert!(transport("https://example.com").is_none());
    let hash = "a".repeat(64);
    assert_eq!(
        transport(&format!("link:sha256:{hash}")).unwrap(),
        Path::new("/run/anima-host-owner").join(hash)
    );
}

#[tokio::test]
async fn h347_authority_depends_on_the_kernel_peer_and_private_parent() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("session");
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o777)).unwrap();
    assert!(bind(&path).is_err());
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o711)).unwrap();
    let listener = bind(&path).unwrap();
    let _session = UnixStream::connect(&path).await.unwrap();
    let (stream, _) = listener.accept().await.unwrap();
    let uid = running_user().unwrap();
    assert!(peer(&stream, uid));
    assert!(!peer(&stream, uid + 1));
}

#[tokio::test]
async fn h347_a_session_is_bounded_and_requires_the_right_peer_and_an_unexpired_credential() {
    use crate::config::origin::Origin;
    use daemon_core::wire::DaemonToken;
    let uid = running_user().unwrap();
    let id = Uuid::now_v7();
    for (other, expired, valid) in [
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ] {
        let (mut writer, reader) = UnixStream::pair().unwrap();
        writer.write_all(id.as_bytes()).await.unwrap();
        writer.write_all(&[1, 0, 0]).await.unwrap();
        let now = chrono::Utc::now();
        let expires = now + chrono::TimeDelta::minutes(if expired { -1 } else { 1 });
        let credential = Credential::received(
            DaemonToken::from_random([42; 32]),
            expires,
            Origin::default_hub(),
            now,
        );
        writer.write_all(&credential.render()).await.unwrap();
        writer.shutdown().await.unwrap();
        let result = receive(reader, uid + u32::from(other)).await;
        assert_eq!(result.is_some(), valid);
        if let Some(session) = result {
            assert_eq!(session.device, id);
            assert_eq!(session.flags, (true, false));
        }
    }
    let (mut writer, reader) = UnixStream::pair().unwrap();
    writer.write_all(&[0; 4096]).await.unwrap();
    assert!(receive(reader, uid).await.is_none());
}
