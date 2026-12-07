use std::path::{Path, PathBuf};
use std::time::Duration;

use agent_threads::control::repositories::{Read, Request};
use agent_threads::control::{Action, Outcome, ProjectChange, Refusal};
use agent_threads::drive::{Mode, Program};
use agent_threads::git::{GitAction, GitOutcome};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{CLAUDE_TURNS, Client, Kit, one_commit};

mod review;
mod status;

pub(super) const CODEX: &str = r#"#!/usr/bin/perl
use strict;
use warnings;
use JSON::PP qw(decode_json encode_json);
$| = 1;
if (($ARGV[0] // '') eq '--version') { print "codex-cli 0.174.0\n"; exit 0; }
if (($ARGV[0] // '') eq 'sandbox') {
    shift @ARGV until !@ARGV || $ARGV[0] eq '--';
    shift @ARGV;
    exec @ARGV or die $!;
}
my $session = '0190b000-0000-7000-8000-000000000001';
my $count = 0;
sub emit { print encode_json($_[0]), "\n"; }
while (my $line = <STDIN>) {
    my $request = decode_json($line);
    my $id = $request->{id};
    next unless defined $id;
    my $method = $request->{method} // '';
    if ($method eq 'thread/start') {
        emit({id => $id, result => {thread => {id => $session}, model => 'made'}});
        emit({method => 'thread/started', params => {thread => {id => $session}}});
    } elsif ($method eq 'turn/start') {
        my $turn = 'workspace-turn-' . ++$count;
        open(my $file, '>>', 'test-turns.jsonl') or die $!;
        print $file encode_json($request->{params}{sandboxPolicy}), "\n";
        close $file or die $!;
        emit({id => $id, result => {turn => {id => $turn}}});
        emit({method => 'turn/started', params => {threadId => $session, turn => {id => $turn, status => 'inProgress'}}});
        emit({method => 'turn/completed', params => {threadId => $session, turn => {id => $turn, status => 'completed'}}});
    } else {
        emit({id => $id, result => {userAgent => 'anima/0.174.0 (workspace fixture)'}});
    }
}
"#;

fn workspace(primary: PathBuf, repositories: Vec<PathBuf>) -> Action {
    Action::StartWorkspace {
        start: Box::new(Action::Start {
            provider_address: None,
            program: Program::Codex,
            folder: primary,
            mode: Mode::Ask,
            model: None,
            effort: None,
            speed: None,
            prompt: "Read both repositories".into(),
            program_path: None,
            draft: None,
            attachments: Vec::new(),
            worktree: true,
            base: None,
        }),
        repositories,
    }
}

async fn call(client: &mut Client, action: Action) -> Outcome {
    let request = client.call(action).await;
    client.done(request).await
}

async fn sandbox(folder: &Path, turn: usize) -> Value {
    let proof = folder.join("test-turns.jsonl");
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            if let Some(policy) = std::fs::read_to_string(&proof).ok().and_then(|text| {
                text.lines()
                    .nth(turn - 1)
                    .and_then(|line| serde_json::from_str(line).ok())
            }) {
                return policy;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the provider's workspace policy")
}

async fn checkpoint(client: &mut Client, thread: Uuid, repository: &str, turn: u32) -> bool {
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            if matches!(call(client, Action::Git { thread, repository: repository.to_owned(), action: GitAction::Checkpoints }).await,
                Outcome::Git { result: GitOutcome::Checkpoints { checkpoints } } if checkpoints.iter().any(|checkpoint| checkpoint.turn == turn)) {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    }).await.unwrap_or(false)
}

async fn listed(client: &mut Client, thread: Uuid) -> Vec<PathBuf> {
    let answer = call(
        client,
        Action::WorkspaceRepository(Request {
            thread,
            read: Read::List,
        }),
    )
    .await;
    let Outcome::WorkspaceRepositories { repositories } = answer else {
        panic!("list the real workspace roots: {answer:?}")
    };
    repositories
        .into_iter()
        .map(|repository| repository.folder)
        .collect()
}

pub(super) async fn start_registered(
    client: &mut Client,
    primary: &Path,
    docs: &Path,
) -> (Uuid, PathBuf) {
    let docs = docs.canonicalize().expect("the selected repository");
    let request = workspace(primary.to_owned(), vec![docs.clone()]);
    assert!(matches!(
        call(client, request.clone()).await,
        Outcome::Refused {
            why: Refusal::FolderNotPermitted
        }
    ));
    assert!(matches!(
        call(
            client,
            Action::ChangeProject {
                change: ProjectChange::Add {
                    folder: docs,
                    name: None
                }
            }
        )
        .await,
        Outcome::Projects { .. }
    ));
    let answer = call(client, request).await;
    let Outcome::Started { thread, folder } = answer else {
        panic!("start the workspace: {answer:?}")
    };
    (thread, folder)
}

#[tokio::test]
async fn a_selected_canonical_repository_gets_its_own_checkpoint_and_scoped_codex_write_root() {
    let mut kit = Kit::unstarted(CLAUDE_TURNS);
    std::fs::write(kit.path("bin/codex"), CODEX).expect("fixture provider");
    let (primary, docs) = (kit.path("work"), kit.path("documentation"));
    std::fs::create_dir(&docs).expect("second project");
    one_commit(&primary);
    one_commit(&docs);
    kit.start();
    let mut client = kit.client().await;
    let (thread, folder) = start_registered(&mut client, &primary, &docs).await;
    let sibling = folder.with_file_name("documentation");
    assert_ne!(sibling, docs);
    assert_eq!(
        listed(&mut client, thread).await,
        [sibling.clone(), folder.clone()]
    );
    assert_eq!(
        sandbox(&folder, 1).await,
        json!({"type": "workspaceWrite", "writableRoots": [&sibling]})
    );
    assert!(checkpoint(&mut client, thread, "work", 1).await);
    assert!(checkpoint(&mut client, thread, "documentation", 1).await);
    std::fs::rename(&sibling, sibling.with_file_name("old-documentation"))
        .expect("move the selected root");
    std::fs::create_dir(&sibling).expect("put a different directory at the same path");
    kit.end_runner();
    kit.start();
    let mut resumed = kit.client().await;
    assert_eq!(
        call(
            &mut resumed,
            Action::Send {
                thread,
                text: "Use the existing workspace".into(),
                attachments: Vec::new(),
                skills: Vec::new()
            }
        )
        .await,
        Outcome::Ok
    );
    assert_eq!(sandbox(&folder, 2).await, json!({"type": "workspaceWrite"}));
}
