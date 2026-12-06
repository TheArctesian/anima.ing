use agent_threads::git::pull_request::{Context, Head, Link, Operation};

use super::{Bench, GitAction, GitOutcome, GitRefusal, PERSON, refused};

#[tokio::test]
async fn a_recorded_pull_request_belongs_to_the_exact_owned_head_and_accepted_destination() {
    let bench = Bench::new().await;
    bench.with_origin().await;
    let folder = bench.worktree().await;
    let setting = "remote.origin.pushurl";
    bench
        .git_in(
            &folder,
            &["config", setting, "https://github.com/example/fixture.git"],
        )
        .await;
    assert_eq!(bench.trust(PERSON).await, GitOutcome::Trusted);
    let initial = context(&bench).await;
    assert!(initial.linked.is_none());
    let invalid = Link {
        project_repository: "project-repo-1".into(),
        expected: Head {
            commit: "0".repeat(40),
            ..initial.head.clone()
        },
        number: 42,
    };
    assert!(refused(&call(&bench, Operation::Attach { link: invalid }).await).is_some());
    assert!(context(&bench).await.linked.is_none());

    let link = Link {
        project_repository: "project-repo-1".into(),
        expected: initial.head,
        number: 42,
    };
    let stored = call(&bench, Operation::Attach { link: link.clone() }).await;
    assert!(matches!(stored, GitOutcome::RecordedPullRequest { .. }));
    let reloaded = context(&bench).await;
    assert_eq!(reloaded.linked, Some(link));

    bench
        .git_in(
            &folder,
            &["config", setting, "https://github.com/example/other.git"],
        )
        .await;
    let rejected = call(
        &bench,
        Operation::Read {
            only_if_linked: true,
        },
    )
    .await;
    assert!(matches!(
        rejected,
        GitOutcome::Refused {
            why: GitRefusal::Changed { .. }
        }
    ));
    assert_eq!(bench.trust(PERSON).await, GitOutcome::Trusted);
    assert!(context(&bench).await.linked.is_none());
}

async fn call(bench: &Bench, operation: Operation) -> GitOutcome {
    bench
        .call(PERSON, GitAction::RecordedPullRequest { operation })
        .await
}

async fn context(bench: &Bench) -> Context {
    let reply = call(
        bench,
        Operation::Read {
            only_if_linked: false,
        },
    )
    .await;
    let GitOutcome::RecordedPullRequest {
        context: Some(context),
    } = reply
    else {
        panic!("Expected a local pull request context, received {reply:?}");
    };
    *context
}
