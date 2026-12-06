use agent_threads::control::repositories::{Read, Request};
use agent_threads::git::read::{Outcome as GitRead, Status};

use super::{
    Action, CLAUDE_TURNS, CODEX, Client, Kit, Outcome, Uuid, call, one_commit, start_registered,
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
    let sibling = folder.with_file_name("documentation");
    std::fs::write(sibling.join("a"), "selected repository change\n").expect("edit sibling");
    std::fs::write(sibling.join("new.txt"), "a new file\n").expect("add to sibling");
    let Outcome::GitRead {
        result: GitRead::Status {
            status: Status { files: 2, .. },
        },
    } = status(&mut client, thread, "documentation").await
    else {
        panic!("the sibling has two changes");
    };
    let Outcome::GitRead {
        result: GitRead::Status {
            status: Status { files: 0, .. },
        },
    } = status(&mut client, thread, "work").await
    else {
        panic!("the primary stays clean");
    };
    assert!(matches!(
        status(&mut client, thread, sibling.to_str().expect("fixture path")).await,
        Outcome::Refused { .. }
    ));
}
