//! TH85 uses verified Claude snapshots through holder transport and daemon restart.

use agent_threads::control::{Action, Change, Outcome, Reply};
use agent_threads::drive::{DriveEvent, Mode, Program, Usage};
use uuid::Uuid;

use super::{Client, Kit, change};

const CLAUDE: &str = r#"#!/usr/bin/perl
use strict;
use warnings;
use JSON::PP qw(decode_json encode_json);
$| = 1;
my $id;
for (my $i = 0; $i < @ARGV; $i++) { $id = $ARGV[$i + 1] if $ARGV[$i] eq '--session-id'; }

sub print_json { print encode_json($_[0]), "\n"; }
sub receipt {
    my ($session, $ordinal, $input, $read, $written, $output, $cost) = @_;
    print_json({
        type => 'result', subtype => 'success', is_error => JSON::PP::false,
        session_id => $session, uuid => "fdaed96e-ea7c-49bd-8963-620b5df1d67$ordinal",
        total_cost_usd => $cost, usage => {input_tokens => 3, output_tokens => 1},
        modelUsage => {synthetic => {
            contextWindow => 200000, inputTokens => $input, cacheReadInputTokens => $read,
            cacheCreationInputTokens => $written, outputTokens => $output,
            provider => 'firstParty', costBasis => $ordinal == 4 ? 'unknown' : 'list', costUSD => $cost,
        }},
    });
}
while (my $line = <STDIN>) {
    my $frame = decode_json($line);
    next unless $frame->{type} eq 'user';
    if ($line =~ /Replay older/) {
        # A reattached reader can receive an earlier complete frame again.
        receipt($id, 1, 13, 100, 11, 3, 0.00015525);
    } elsif ($line =~ /Wrong session/) {
        receipt('11111111-1111-4111-8111-111111111111', 9, 1000, 2000, 3000, 100, 9);
    } elsif ($line =~ /Second fixture/) {
        receipt($id, 2, 50, 300, 33, 10, 0.00051375);
        receipt($id, 2, 50, 300, 33, 10, 0.00051375);
    } elsif ($line =~ /Unpriced usage/) {
        receipt($id, 4, 64, 640, 68, 21, 0.000954);
    } elsif ($line =~ /Complete price/) {
        receipt($id, 5, 64, 640, 68, 21, 0.000954);
    } elsif ($line =~ /Understated price/) {
        receipt($id, 6, 74, 660, 70, 23, 0.0008);
    } elsif ($line =~ /Repaired price/) {
        receipt($id, 8, 74, 660, 70, 23, 0.0011);
    } elsif ($line =~ /New usage/) {
        receipt($id, 3, 55, 600, 66, 19, 0.0008775);
    } else {
        print_json({type => 'system', subtype => 'init', claude_code_version => '2.1.332', session_id => $id});
        receipt($id, 1, 13, 100, 11, 3, 0.00015525);
    }
}
"#;

#[tokio::test]
async fn th85_claude_snapshot_survives_restart_and_old_receipts_do_not_add_usage() {
    let mut kit = Kit::with(CLAUDE);
    let mut watch = kit.client().await;
    assert_eq!(call(&mut watch, Action::Watch).await, Outcome::Ok);
    let thread = start_claude(&kit).await;
    ended(&mut watch, thread).await;
    let mut calls = kit.client().await;
    assert_snapshot(&mut calls, thread, (124, 3, Some(0.000_155_25))).await;
    send_and_wait(&mut calls, &mut watch, thread, "Second fixture").await;
    ended(&mut watch, thread).await;
    assert_snapshot(&mut calls, thread, (383, 10, Some(0.000_513_75))).await;
    let (mut calls, mut watch) = restart(&mut kit).await;
    assert_snapshot(&mut calls, thread, (383, 10, Some(0.000_513_75))).await;
    send_and_wait(&mut calls, &mut watch, thread, "Replay older").await;
    assert_snapshot(&mut calls, thread, (383, 10, Some(0.000_513_75))).await;
    send_and_wait(&mut calls, &mut watch, thread, "Wrong session").await;
    assert_snapshot(&mut calls, thread, (383, 10, Some(0.000_513_75))).await;
    send_and_wait(&mut calls, &mut watch, thread, "New usage").await;
    assert_snapshot(&mut calls, thread, (721, 19, Some(0.000_877_5))).await;
    send_and_wait(&mut calls, &mut watch, thread, "Unpriced usage").await;
    assert_snapshot(&mut calls, thread, (772, 21, None)).await;
    send_and_wait(&mut calls, &mut watch, thread, "Complete price").await;
    assert_snapshot(&mut calls, thread, (772, 21, Some(0.000_954))).await;
    send_and_wait(&mut calls, &mut watch, thread, "Understated price").await;
    assert_snapshot(&mut calls, thread, (804, 23, None)).await;

    let (mut calls, mut watch) = restart(&mut kit).await;
    send_and_wait(&mut calls, &mut watch, thread, "Understated price").await;
    assert_snapshot(&mut calls, thread, (804, 23, None)).await;
    send_and_wait(&mut calls, &mut watch, thread, "Repaired price").await;
    assert_snapshot(&mut calls, thread, (804, 23, Some(0.001_1))).await;
}

async fn start_claude(kit: &Kit) -> Uuid {
    let started = call(
        &mut kit.client().await,
        Action::Start {
            program: Program::ClaudeCode,
            folder: kit.path("work"),
            provider_address: None,
            mode: Mode::Ask,
            model: None,
            effort: None,
            speed: None,
            prompt: "Initial fixture".to_owned(),
            program_path: None,
            draft: None,
            attachments: vec![],
            worktree: false,
            base: None,
            profile: None,
        },
    )
    .await;
    let Outcome::Started { thread, .. } = started else {
        panic!("start synthetic Claude: {started:?}")
    };
    thread
}

async fn restart(kit: &mut Kit) -> (Client, Client) {
    kit.end_runner();
    kit.start();
    let (calls, mut watch) = (kit.client().await, kit.client().await);
    assert_eq!(call(&mut watch, Action::Watch).await, Outcome::Ok);
    (calls, watch)
}

async fn call(client: &mut Client, action: Action) -> Outcome {
    let id = client.call(action).await;
    client.done(id).await
}

async fn ended(client: &mut Client, thread: Uuid) {
    client
        .until(|reply| {
            matches!(reply, Reply::Update(update) if update.thread == thread)
                && matches!(
                    change(reply),
                    Some(Change::Said {
                        event: DriveEvent::TurnEnded { .. }
                    })
                )
        })
        .await;
}

async fn send_and_wait(client: &mut Client, watch: &mut Client, thread: Uuid, text: &str) {
    assert_eq!(
        call(
            client,
            Action::Send {
                thread,
                text: text.to_owned(),
                attachments: vec![],
                skills: vec![]
            }
        )
        .await,
        Outcome::Ok
    );
    ended(watch, thread).await;
}

async fn assert_snapshot(client: &mut Client, thread: Uuid, expected: (u64, u64, Option<f64>)) {
    let Outcome::Threads { threads, .. } = call(client, Action::List).await else {
        panic!("read the local runner inventory");
    };
    let Some(Usage {
        input,
        output,
        cost_usd,
        session_total: true,
        ..
    }) = threads
        .iter()
        .find(|row| row.id == thread)
        .and_then(|row| row.usage.as_ref())
    else {
        panic!("runner task has no verified Claude usage");
    };
    assert_eq!((*input, *output, *cost_usd), expected);
}
