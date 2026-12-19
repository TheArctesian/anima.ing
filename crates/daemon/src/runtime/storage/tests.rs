use super::*;
#[test]
fn workspace_discovery_and_policy_never_accept_remote_paths() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().canonicalize().unwrap();
    let root = path.to_str().unwrap();
    let link = path.join("link");
    std::os::unix::fs::symlink("/", &link).unwrap();
    assert_eq!(
        discover(&[root, link.to_str().unwrap(), "/does-not-exist-anima"]),
        vec![root]
    );
    assert!(FolderPolicy::default().enabled(root));
    let mut policy = FolderPolicy {
        recovery: vec![],
        selected: Some(vec![daemon_core::wire::folder_id(root)]),
    };
    assert!(policy.valid() && policy.enabled(root) && !policy.enabled("/etc"));
    policy.selected = Some(vec![]);
    assert!(policy.valid() && !policy.enabled(root));
    policy.selected = Some(vec![root.to_owned()]);
    assert!(!policy.valid());
}

#[test]
fn workspace_scan_never_follows_links_or_reports_partial_sizes() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().canonicalize().unwrap();
    std::fs::write(path.join("one"), [1; 4096]).unwrap();
    let (dir, _) = open(&path).unwrap();
    let measure = |left| {
        Scan {
            left,
            cancel: None,
            end: Instant::now() + Duration::from_secs(2),
        }
        .size(&dir, 0)
    };
    let bytes = measure(1).unwrap();
    std::os::unix::fs::symlink("/", path.join("link")).unwrap();
    assert!(open(&path.join("link")).is_none());
    assert_eq!(measure(2), Some(bytes));
    assert_eq!(measure(1), Some(bytes));
    std::fs::hard_link(path.join("one"), path.join("two")).unwrap();
    assert_eq!(measure(3), None);
}

#[tokio::test]
async fn workspace_worker_waits_for_policy_and_rescans_after_changes() {
    use std::os::unix::fs::PermissionsExt as _;
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let cfg = root.join("folders.json");
    let folder = root.join("cache");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(&cfg, serde_json::to_vec(&[folder]).unwrap()).unwrap();
    std::fs::set_permissions(&cfg, std::fs::Permissions::from_mode(0o600)).unwrap();
    let (policy, rx) = tokio::sync::watch::channel(None);
    let (events, mut reports) = tokio::sync::mpsc::channel(2);
    let task = tokio::spawn(run(cfg, rx, events));
    for (selected, expected) in [(Some(Vec::new()), None), (None, Some(0))] {
        policy
            .send(Some(FolderPolicy {
                selected,
                recovery: vec![],
            }))
            .unwrap();
        let result = tokio::time::timeout(Duration::from_secs(5), reports.recv())
            .await
            .unwrap();
        let Some(Event::Storage(report)) = result else {
            panic!("missing storage report")
        };
        assert_eq!(report.folders[0].bytes, expected);
    }
    drop(policy);
    task.await.unwrap();
}
