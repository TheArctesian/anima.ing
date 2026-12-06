use agent_threads::control::repositories::{Read, Request};
use agent_threads::git::read::{Outcome as GitRead, Status};

use super::{
    Action, CLAUDE_TURNS, CODEX, Client, Kit, Outcome, Uuid, call, checkpoint, one_commit,
    start_registered,
};

async fn status(client: &mut Client, thread: Uuid, repository: &str) -> Outcome {
    call(
        client,
        Action::WorkspaceRepository(Request {
            thread,
            read: Read::Status {
                repository: repository.to_owned(),
            },
        }),
    )
    .await
}

async fn file_count(client: &mut Client, thread: Uuid, repository: &str) -> usize {
    let answer = status(client, thread, repository).await;
    let Outcome::GitRead {
        result: GitRead::Status {
            status: Status { files, .. },
        },
    } = answer
    else {
        panic!("expected a registered repository status: {answer:?}");
    };
    files
}

#[tokio::test]
async fn git_status_reports_only_the_selected_registered_worktree() {
    let mut kit = Kit::unstarted(CLAUDE_TURNS);
    std::fs::write(kit.path("bin/codex"), CODEX).expect("fixture provider");
    let (primary, sibling) = (kit.path("work"), kit.path("documentation"));
    std::fs::create_dir(&sibling).expect("another project");
    one_commit(&primary);
    one_commit(&sibling);
    kit.start();
    let mut client = kit.client().await;
    let (thread, folder) = start_registered(&mut client, &primary, &sibling).await;
    assert!(checkpoint(&mut client, thread, "work", 1).await);
    let primary_before = file_count(&mut client, thread, "work").await;
    let sibling_before = file_count(&mut client, thread, "documentation").await;
    let sibling = folder.with_file_name("documentation");
    std::fs::write(sibling.join("a"), "selected repository change\n").expect("edit sibling");
    std::fs::write(sibling.join("new.txt"), "a new file\n").expect("add to sibling");
    assert_eq!(
        file_count(&mut client, thread, "documentation").await,
        sibling_before + 2
    );
    assert_eq!(
        file_count(&mut client, thread, "work").await,
        primary_before
    );
    assert!(matches!(
        status(&mut client, thread, sibling.to_str().expect("fixture path")).await,
        Outcome::Refused { .. }
    ));
}
