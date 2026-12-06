use super::{Bench, GitAction, GitOutcome, GitRefusal, PERSON, PUSH, commit, refused};

#[tokio::test]
async fn remote_check_reports_a_push_made_outside_anima_without_writing_tracking_refs() {
    let bench = Bench::new().await;
    bench.with_origin().await;
    let folder = bench.worktree().await;
    assert!(matches!(
        bench.call(PERSON, PUSH).await,
        GitOutcome::Pushed { .. }
    ));
    std::fs::write(folder.join("a.txt"), "external push\n").expect("write worktree change");
    let GitOutcome::Committed {
        commit: wanted,
        branch: Some(branch),
    } = bench
        .call(PERSON, commit("remote evidence", None, None))
        .await
    else {
        panic!("could not make a commit on the worktree branch");
    };
    let origin = bench.project.with_file_name("origin.git");
    let push_ref = format!("HEAD:refs/heads/{branch}");
    bench
        .git_in(
            &folder,
            &["push", origin.to_str().expect("remote path"), &push_ref],
        )
        .await;
    let tracking_ref = format!("refs/remotes/origin/{branch}");
    let tracked_before = bench
        .git_in(&folder, &["for-each-ref", &tracking_ref])
        .await;
    let report = bench.call(PERSON, GitAction::AskRemote).await;
    let GitOutcome::RemoteChecked(report) = report else {
        panic!("no remote result: {report:?}");
    };
    assert!(!report.failed && !report.from_anima);
    assert_eq!(report.commit.as_deref(), Some(wanted.as_str()));
    assert_eq!(
        bench.status(PERSON).await.remote_check.as_ref(),
        Some(&report)
    );
    assert_eq!(
        bench
            .git_in(&folder, &["for-each-ref", &tracking_ref])
            .await,
        tracked_before
    );

    bench
        .git_in(&folder, &["config", "remote.origin.pushurl", "/unaccepted"])
        .await;
    assert!(bench.status(PERSON).await.remote_check.is_none());
    assert!(matches!(
        bench.call(PERSON, GitAction::AskRemote).await,
        GitOutcome::Refused {
            why: GitRefusal::Changed { .. }
        }
    ));
}

#[tokio::test]
async fn a_reviewed_push_refuses_a_new_destination_and_sends_only_the_reviewed_commit() {
    let bench = Bench::new().await;
    bench.with_origin().await;
    let folder = bench.worktree().await;
    std::fs::write(folder.join("a.txt"), "first reviewed change\n").unwrap();
    let GitOutcome::Committed {
        commit: expected, ..
    } = bench.call(PERSON, commit("reviewed", None, None)).await
    else {
        panic!("commit failed");
    };
    let GitOutcome::PushPreview {
        review,
        branch,
        commit,
        ..
    } = bench.call(PERSON, GitAction::PreviewPush).await
    else {
        panic!("push preview failed");
    };
    assert_eq!(commit, expected);
    let other = bench.project.with_file_name("other.git");
    std::fs::create_dir(&other).expect("second local destination");
    let config = "remote.origin.pushurl";
    bench.git_in(&other, &["init", "--quiet", "--bare"]).await;
    bench
        .git_in(&folder, &["config", config, other.to_str().unwrap()])
        .await;
    assert_eq!(bench.trust(PERSON).await, GitOutcome::Trusted);
    assert!(matches!(
        bench.call(PERSON, GitAction::ConfirmPush { review }).await,
        GitOutcome::Refused { .. }
    ));
    let heads = bench.git_in(&other, &["for-each-ref", "refs/heads"]).await;
    assert_eq!(heads, "");

    let GitOutcome::PushPreview { review, .. } = bench.call(PERSON, GitAction::PreviewPush).await
    else {
        panic!("new destination preview failed");
    };
    std::fs::write(folder.join("a.txt"), "later uncommitted edit\n").unwrap();
    assert!(matches!(
        bench.call(PERSON, GitAction::ConfirmPush { review }).await,
        GitOutcome::Pushed {
            up_to_date: false,
            ..
        }
    ));
    assert_eq!(
        bench.git_in(&other, &["rev-parse", &branch]).await,
        expected
    );
    assert_eq!(
        std::fs::read_to_string(folder.join("a.txt")).unwrap(),
        "later uncommitted edit\n"
    );
    assert!(matches!(
        bench.call(PERSON, GitAction::ConfirmPush { review }).await,
        GitOutcome::Refused { .. }
    ));
}

#[tokio::test]
async fn a_push_receipt_applies_only_to_the_destination_that_received_the_commit() {
    let bench = Bench::new().await;
    bench.with_origin().await;
    let folder = bench.worktree().await;
    std::fs::write(folder.join("a.txt"), "changed\n").expect("a file");
    assert!(matches!(
        bench.call(PERSON, commit("change", None, None)).await,
        GitOutcome::Committed { .. }
    ));
    let first = bench.call(PERSON, PUSH).await;
    let GitOutcome::Pushed {
        branch,
        up_to_date: false,
        ..
    } = first
    else {
        panic!("no first push: {first:?}");
    };

    // Page preparation performs no network I/O, even for a forge URL.
    let url = "remote.origin.pushurl";
    bench
        .git_in(
            &folder,
            &["config", url, "https://github.com/example/fixture.git"],
        )
        .await;
    let new_page = bench.call(PERSON, GitAction::PullRequest).await;
    assert_eq!(refused(&new_page), Some(&GitRefusal::NotPushed));

    let second = bench.project.with_file_name("second.git");
    std::fs::create_dir(&second).expect("second local destination");
    bench.git_in(&second, &["init", "--quiet", "--bare"]).await;
    bench
        .git_in(&folder, &["config", url, second.to_str().expect("path")])
        .await;
    assert_eq!(bench.trust(PERSON).await, GitOutcome::Trusted);
    let second_push = bench.call(PERSON, PUSH).await;
    assert!(
        matches!(
            second_push,
            GitOutcome::Pushed {
                up_to_date: false,
                ..
            }
        ),
        "{second_push:?}"
    );
    assert_eq!(
        bench
            .git_in(&second, &["log", "--format=%s", &branch])
            .await,
        "change\nfirst"
    );
}

#[tokio::test]
async fn tc7_push_pins_the_consent_destination_even_with_global_url_rewrites() {
    let bench = Bench::new().await;
    bench.with_origin().await;
    let folder = bench.worktree().await;
    let origin = bench.project.with_file_name("origin.git");
    let other = bench.project.with_file_name("rewritten.git");
    std::fs::create_dir(&other).expect("second local destination");
    bench.git_in(&other, &["init", "--quiet", "--bare"]).await;
    let global = bench.project.with_file_name("person").join(".gitconfig");
    std::fs::write(
        &global,
        format!(
            "[url \"{}\"]\n insteadOf = {}\n pushInsteadOf = {}\n",
            other.display(),
            origin.display(),
            origin.display(),
        ),
    )
    .expect("synthetic global configuration");
    std::fs::write(folder.join("a.txt"), "new change\n").expect("work");
    assert!(matches!(
        bench.call(PERSON, commit("pin", None, None)).await,
        GitOutcome::Committed { .. }
    ));
    let status = bench.status(PERSON).await;
    assert_eq!(status.push_url.as_deref(), origin.to_str());
    let outcome = bench.call(PERSON, PUSH).await;
    assert!(
        matches!(&outcome, GitOutcome::Pushed { url, .. } if Some(url.as_str()) == origin.to_str()),
        "{outcome:?}"
    );
    let names = ["for-each-ref", "--format=%(refname)"];
    assert!(
        bench
            .git_in(&origin, &names)
            .await
            .contains("refs/heads/anima/123456789abcdef0123456789abcdef0")
    );
    assert_eq!(bench.git_in(&other, &names).await, "");
}
