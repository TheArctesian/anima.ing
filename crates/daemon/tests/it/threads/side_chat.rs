//! TH81 through the real runner and holder, with an isolated app-server stand-in.

use std::path::Path;
use std::time::Duration;

use agent_threads::control::{Action, Change, Lineage, Outcome, Refusal, Reply, RunState};
use agent_threads::drive::{DriveEvent, Mode, Program};
use serde_json::Value;
use uuid::Uuid;

use super::runner::{CLAUDE, Client, Kit, change};

const PARENT: &str = "0190b000-0000-7000-8000-000000000001";
const CHILD: &str = "0190b000-0000-7000-8000-000000000002";
const FIRST: &str = "parent-turn-1";
const SECOND: &str = "parent-turn-2";
const MODEL: &str = "fixture-model";

const CODEX: &str = r#"#!/usr/bin/perl
use strict;
use warnings;
use JSON::PP qw(decode_json encode_json);
$| = 1;
my $parent = '0190b000-0000-7000-8000-000000000001';
my $child = '0190b000-0000-7000-8000-000000000002';
my $model = 'fixture-model';
my $session = $parent;
my $count = 0;

sub say_json { print encode_json($_[0]), "\n"; }
sub reply { say_json({id => $_[0], result => $_[1]}); }
sub note { say_json({method => $_[0], params => $_[1]}); }

while (my $line = <STDIN>) {
    my $request = decode_json($line);
    my $method = $request->{method} // '';
    my $params = $request->{params} // {};
    my $id = $request->{id};
    open my $seen, '>>', 'side-chat-wire.jsonl' or die $!;
    print $seen $line;
    close $seen or die $!;
    next unless defined $id;
    if ($method eq 'thread/start') {
        reply($id, {thread => {id => $parent}, model => $model, modelProvider => 'fixture'});
        note('thread/started', {thread => {id => $parent}});
    } elsif ($method eq 'turn/start') {
        my $turn = $session eq $parent ? 'parent-turn-' . ++$count : 'child-turn-1';
        reply($id, {turn => {id => $turn}});
        note('turn/started', {threadId => $session, turn => {id => $turn, status => 'inProgress'}});
        note('turn/completed', {threadId => $session, turn => {id => $turn, status => 'completed'}});
    } elsif ($method eq 'config/read') {
        my $config = -f 'enabled-mcp'
            ? {mcp_servers => {fixture => {command => '/bin/false', enabled => JSON::PP::true}}}
            : {};
        reply($id, {config => $config, origins => {}});
    } elsif ($method eq 'thread/fork') {
        $session = $child;
        my $turns = [{id => 'parent-turn-1', status => 'completed'}];
        push @$turns, {id => 'parent-turn-2', status => 'completed'} if -f 'shifted-fork';
        reply($id, {
            thread => {id => $child, forkedFromId => $parent, turns => $turns},
            model => $model, modelProvider => 'fixture', approvalPolicy => 'never', cwd => $params->{cwd},
            sandbox => {type => 'readOnly', networkAccess => (-f 'widened-fork' ? JSON::PP::true : JSON::PP::false)},
        });
    } elsif ($method eq 'thread/goal/get') {
        select(undef, undef, undef, 0.01) until -f 'release-goal';
        my $goal = -f 'active-goal' ? {status => 'active'} : undef;
        if (-f 'early-turn') {
            print encode_json({method => 'turn/started', params => {threadId => $session, turn => {id => 'unsolicited', status => 'inProgress'}}})
                . "\n" . encode_json({id => $id, result => {goal => $goal}}) . "\n";
        } else {
            reply($id, {goal => $goal});
        }
    } else {
        reply($id, {});
    }
}
"#;

fn kit() -> Kit {
    let mut kit = Kit::unstarted(CLAUDE);
    std::fs::write(kit.path("bin/codex"), CODEX).expect("write synthetic app-server");
    kit.start();
    kit
}

fn request(parent: Uuid, source_turn: &str) -> Action {
    Action::SideChat {
        parent,
        source_turn: source_turn.to_owned(),
    }
}

fn send(thread: Uuid, text: &str) -> Action {
    Action::Send {
        thread,
        text: text.to_owned(),
        attachments: Vec::new(),
        skills: Vec::new(),
    }
}

async fn call(client: &mut Client, action: Action) -> Outcome {
    let id = client.call(action).await;
    client.done(id).await
}

fn refused(outcome: &Outcome) -> bool {
    matches!(
        outcome,
        Outcome::Refused {
            why: Refusal::CannotChange { .. }
        }
    )
}

async fn ended(watch: &mut Client, thread: Uuid, source: &str) {
    watch
        .until(|reply| {
            matches!(reply, Reply::Update(update) if update.thread == thread)
                && matches!(change(reply), Some(Change::Said { event: DriveEvent::TurnEnded {
                    source_turn: Some(turn), ..
                }}) if turn == source)
        })
        .await;
}

async fn parent(kit: &Kit, calls: &mut Client, watch: &mut Client) -> Uuid {
    assert_eq!(call(watch, Action::Watch).await, Outcome::Ok);
    let start = call(
        calls,
        Action::Start {
            provider_address: None,
            program: Program::Codex,
            folder: kit.path("work"),
            mode: Mode::FullAccess,
            model: Some(MODEL.to_owned()),
            effort: None,
            speed: None,
            prompt: "first parent prompt".to_owned(),
            program_path: None,
            draft: None,
            attachments: Vec::new(),
            worktree: false,
            base: None,
        },
    )
    .await;
    let Outcome::Started { thread, .. } = start else {
        panic!("start local synthetic Codex: {start:?}");
    };
    ended(watch, thread, FIRST).await;
    assert_eq!(
        call(calls, send(thread, "second parent prompt")).await,
        Outcome::Ok
    );
    ended(watch, thread, SECOND).await;
    thread
}

fn wire(folder: &Path, method: &str) -> Vec<Value> {
    std::fs::read_to_string(folder.join("side-chat-wire.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|frame| frame["method"] == method)
        .collect()
}

async fn goal_requested(folder: &Path) {
    tokio::time::timeout(Duration::from_secs(10), async {
        while wire(folder, "thread/goal/get").is_empty() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("side chat sends its goal check");
}

fn assert_fork_wire(folder: &Path) {
    let forks = wire(folder, "thread/fork");
    assert_eq!(forks.len(), 1);
    let params = &forks[0]["params"];
    assert_eq!(params["threadId"], PARENT);
    assert_eq!(params["lastTurnId"], FIRST);
    assert_eq!(params["model"], MODEL);
    assert_eq!(params["sandbox"], "read-only");
    assert_eq!(params["approvalPolicy"], "never");
    assert_eq!(params["config"]["features"]["goals"], false);
    assert_eq!(
        wire(folder, "thread/goal/get")[0]["params"]["threadId"],
        CHILD
    );
    assert_eq!(wire(folder, "turn/start").len(), 2, "only the parent ran");
}

async fn assert_saved_child(kit: &Kit, calls: &mut Client, parent: Uuid, child: Uuid) {
    let Outcome::Threads { threads, .. } = call(calls, Action::List).await else {
        panic!("list the runner rows");
    };
    let row = threads
        .iter()
        .find(|row| row.id == child)
        .expect("side chat row");
    assert_eq!(
        row.lineage,
        Some(Lineage {
            parent,
            source_turn: FIRST.to_owned()
        })
    );
    assert_eq!(row.session.as_deref(), Some(CHILD));
    assert_eq!(row.state, RunState::Idle);
    let record = std::fs::read(kit.threads().join("threads.json")).expect("runner record");
    let record: Value = serde_json::from_slice(&record).expect("saved thread rows");
    let saved = record["threads"]
        .as_array()
        .expect("saved rows")
        .iter()
        .find(|entry| entry["row"]["id"] == child.to_string())
        .expect("child is durable at Started");
    assert_eq!(saved["row"]["session"], CHILD);
    assert_eq!(
        saved["row"]["lineage"],
        serde_json::to_value(&row.lineage).expect("lineage wire shape")
    );
}

#[tokio::test]
async fn th81_side_chat_verifies_the_selected_fork_before_it_can_send_a_turn() {
    let kit = kit();
    let folder = kit.path("work");
    let mut calls = kit.client().await;
    let mut watch = kit.client().await;
    let parent = parent(&kit, &mut calls, &mut watch).await;
    let opening = calls.call(request(parent, FIRST)).await;
    goal_requested(&folder).await;

    let list = calls.call(Action::List).await;
    let ready = calls
        .until(|reply| matches!(reply, Reply::Done { id, .. } if *id == opening || *id == list))
        .await;
    assert!(
        matches!(ready, Reply::Done { id, .. } if id == list),
        "the side chat cannot start before Codex returns a null goal: {ready:?}"
    );
    assert_fork_wire(&folder);

    std::fs::write(folder.join("release-goal"), "").expect("allow null goal receipt");
    let Outcome::Started { thread: child, .. } = calls.done(opening).await else {
        panic!("the verified side chat starts");
    };
    assert_saved_child(&kit, &mut calls, parent, child).await;
    assert_eq!(
        wire(&folder, "turn/start").len(),
        2,
        "opening does not prompt Codex"
    );

    assert_eq!(
        call(&mut calls, send(child, "explicit child prompt")).await,
        Outcome::Ok
    );
    ended(&mut watch, child, "child-turn-1").await;
    let turns = wire(&folder, "turn/start");
    let prompts: Vec<_> = turns
        .iter()
        .filter(|frame| frame["params"]["threadId"] == CHILD)
        .collect();
    assert_eq!(prompts.len(), 1);
    let explicit = &prompts[0]["params"];
    assert_eq!(explicit["input"][0]["text"], "explicit child prompt");
    assert_eq!(explicit["approvalPolicy"], "never");
    assert_eq!(
        explicit["sandboxPolicy"],
        serde_json::json!({"type": "readOnly", "networkAccess": false})
    );
}

#[tokio::test]
async fn th81_side_chat_refuses_unknown_anchors_and_unverified_forks() {
    let kit = kit();
    let folder = kit.path("work");
    let mut calls = kit.client().await;
    let mut watch = kit.client().await;
    let parent = parent(&kit, &mut calls, &mut watch).await;
    assert!(refused(
        &call(&mut calls, request(parent, "unknown-turn")).await
    ));
    assert_eq!(wire(&folder, "thread/fork"), [] as [Value; 0]);

    let enabled_mcp = folder.join("enabled-mcp");
    std::fs::write(&enabled_mcp, "").expect("enable synthetic MCP");
    assert!(
        refused(&call(&mut calls, request(parent, FIRST)).await),
        "a configured MCP server makes the side chat unavailable"
    );
    assert_eq!(wire(&folder, "config/read").len(), 1);
    assert!(
        wire(&folder, "thread/fork").is_empty(),
        "the preflight must refuse before fork"
    );
    std::fs::remove_file(enabled_mcp).expect("disable synthetic MCP");
    std::fs::write(folder.join("release-goal"), "").expect("allow goal receipt");
    for (case, checks) in [
        ("shifted-fork", 0),
        ("widened-fork", 0),
        ("active-goal", 1),
        ("early-turn", 2),
    ] {
        let flag = folder.join(case);
        std::fs::write(&flag, "").expect("select invalid provider response");
        assert!(
            refused(&call(&mut calls, request(parent, FIRST)).await),
            "the runner refuses {case}"
        );
        assert_eq!(wire(&folder, "thread/goal/get").len(), checks, "{case}");
        std::fs::remove_file(flag).expect("clear provider response");
    }
    assert_eq!(
        wire(&folder, "thread/fork").len(),
        4,
        "each invalid provider case reached fork"
    );
    assert_eq!(
        wire(&folder, "turn/start").len(),
        2,
        "no refused child was prompted"
    );
}
