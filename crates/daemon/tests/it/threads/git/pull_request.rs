use agent_threads::control::{Action, Outcome};
use agent_threads::git::{GitOutcome, GitRefusal, workspace};
use uuid::Uuid;

use super::{CLAUDE_TURNS, Client, Kit, git, one_commit, workspace::start};

async fn open(client: &mut Client, thread: Uuid) -> Outcome {
    let ask = client
        .call(Action::WorkspacePullRequest(workspace::PullRequest {
            thread,
        }))
        .await;
    client.done(ask).await
}

#[tokio::test]
async fn pull_request_page_resolves_the_registered_thread_and_requires_its_push_receipt() {
    let kit = Kit::with(CLAUDE_TURNS);
    let checkout = kit.path("work");
    one_commit(&checkout);
    git(&checkout, &["branch", "-M", "main"]);
    git(
        &checkout,
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/example/work.git",
        ],
    );
    let mut client = kit.client().await;
    let watch = client.call(Action::Watch).await;
    client.done(watch).await;

    let (registered, _) = start(&mut client, &checkout, true).await;
    let (ordinary, _) = start(&mut client, &checkout, false).await;
    assert_eq!(
        open(&mut client, registered).await,
        Outcome::Git {
            result: GitOutcome::Refused {
                why: GitRefusal::NotPushed
            }
        }
    );
    assert_eq!(
        open(&mut client, ordinary).await,
        Outcome::Git {
            result: GitOutcome::Refused {
                why: GitRefusal::NoWorktree
            }
        }
    );
}
