//! The pure parts of the drive (TH193; K12 Sections 7.3 and 7.4): the turn, the thread and the
//! bounded line of the program.

use std::path::PathBuf;

use agent_threads::drive::{
    DriveEvent, ProgramRequestId, ProgramState, Prompt, Request, RequestKind, TurnOutcome,
};
use anima_runner_channel::message::Program;
use chrono::{DateTime, TimeZone as _, Utc};
use proptest::prelude::*;
use serde_json::Value;
use uuid::Uuid;

use super::{
    conversation::{Conversation, Finish},
    transcript::{BufferFull, ENTRY_MOST, HELD_MOST, Transcript, entry},
    vendor::{Line, next_line},
};

fn at(second: i64) -> DateTime<Utc> {
    Utc.timestamp_opt(1_800_000_000 + second, 0)
        .single()
        .expect("a time")
}

fn said(text: &str) -> DriveEvent {
    DriveEvent::Message {
        text: text.to_owned(),
        parent: None,
    }
}

fn reply(id: i64, ok: bool) -> DriveEvent {
    DriveEvent::Reply {
        id: ProgramRequestId::Number(id),
        ok,
        result: Value::Null,
    }
}

#[test]
fn thr_275_codex_starts_its_thread_in_the_workspace_and_then_its_one_turn() {
    let prompt = Prompt::plain("fix the test");
    let (mut talk, first) = Conversation::open(Program::Codex, PathBuf::from("/work/w1"), &prompt);
    assert_eq!(first.len(), 1);
    assert!(first[0].contains("\"initialize\""));
    let (lines, end) = talk.heard(&reply(1, true), &prompt);
    assert_eq!(end, None);
    assert!(lines[0].contains("initialized") && lines[1].contains("thread/start"));
    assert!(lines[1].contains("/work/w1"));
    let session = DriveEvent::Session {
        id: "thread-9".to_owned(),
        model: None,
        mode: None,
    };
    let (lines, _) = talk.heard(&session, &prompt);
    assert!(lines[0].contains("turn/start") && lines[0].contains("thread-9"));
    assert!(lines[0].contains("fix the test"));
    let (lines, _) = talk.heard(&session, &prompt);
    assert!(lines.is_empty(), "one turn only");
    let ended = DriveEvent::TurnEnded {
        outcome: TurnOutcome::Completed,
        source_turn: None,
        detail: None,
        refused: 0,
    };
    assert_eq!(
        talk.heard(&ended, &prompt).1,
        Some(Finish::Turn(TurnOutcome::Completed))
    );
}

#[test]
fn thr_046_a_refused_start_or_an_unknown_line_that_waits_ends_the_turn() {
    let prompt = Prompt::plain("p");
    let (mut talk, _) = Conversation::open(Program::Codex, PathBuf::from("/w"), &prompt);
    assert_eq!(
        talk.heard(&reply(1, false), &prompt).1,
        Some(Finish::Refused)
    );
    let (mut talk, first) = Conversation::open(Program::ClaudeCode, PathBuf::from("/w"), &prompt);
    assert_eq!(first.len(), 2, "initialize, then the prompt");
    let unknown = DriveEvent::Unknown {
        what: "x".to_owned(),
        stops_turn: true,
    };
    assert_eq!(talk.heard(&unknown, &prompt).1, Some(Finish::Refused));
}

#[test]
fn thr_275_a_request_of_the_program_is_never_answered_by_the_run() {
    let prompt = Prompt::plain("p");
    let (mut talk, _) = Conversation::open(Program::ClaudeCode, PathBuf::from("/w"), &prompt);
    let request = DriveEvent::Request(Request {
        id: ProgramRequestId::Text("r1".to_owned()),
        kind: RequestKind::Command,
        tool: "Bash".to_owned(),
        subject: "rm -rf /".to_owned(),
        diff: None,
        input: Value::Null,
        session_rules: Vec::new(),
        offered: Vec::new(),
        questions: Vec::new(),
    });
    assert_eq!(talk.heard(&request, &prompt), (Vec::new(), None));
}

#[test]
fn k12_7_3_entries_have_contiguous_sequences_and_the_summary_of_the_thread() {
    let run = Uuid::from_u128(7);
    let mut thread = Transcript::new(run, Program::Codex, at(0));
    let working = DriveEvent::State {
        state: ProgramState::Working,
    };
    let first = thread
        .record(working, 0, at(1))
        .expect("room")
        .expect("an entry");
    let second = thread
        .record(said("hello"), 0, at(2))
        .expect("room")
        .expect("an entry");
    let skipped = thread.record(reply(1, true), 0, at(3)).expect("room");
    let last = thread.ended(2, at(4)).expect("room");
    assert_eq!(
        skipped.map(|events| events.sequence),
        None,
        "a reply is no entry"
    );
    assert_eq!([first.sequence, second.sequence, last.sequence], [1, 2, 3]);
    assert_eq!(second.summary["state"], "working");
    assert_eq!(second.summary["runnerId"], run.to_string());
    assert_eq!(second.summary["revision"], 2);
    assert_eq!(second.entries[0]["sequence"], 2);
    assert_eq!(second.entries[0]["content"]["change"], "said");
    assert_eq!(last.summary["state"], "stopped");
    assert_eq!(last.summary["startedAt"], "2027-01-15T08:00:00.000Z");
}

#[test]
fn log_007_an_entry_is_redacted_and_one_over_32_kib_is_omitted() {
    let secret = "ghs_FAKEfake0123456789FAKEfake0123456789";
    let kept = entry(said(&format!("token {secret}\0 end"))).expect("an entry");
    let text = kept.to_string();
    assert!(
        !text.contains(secret) && !text.contains("\\u0000"),
        "{text}"
    );
    let large = entry(said(&"x".repeat(ENTRY_MOST + 1))).expect("an entry");
    assert_eq!(large["change"], "omitted");
    assert_eq!(large["reason"], "entry_size");
}

#[test]
fn k12_7_3_the_events_that_wait_for_the_hub_stop_at_4_mib_and_an_ack_frees_them() {
    let mut thread = Transcript::new(Uuid::from_u128(1), Program::ClaudeCode, at(0));
    let block = "y".repeat(ENTRY_MOST - 200);
    let mut sent = 0;
    let full = loop {
        match thread.record(said(&block), 0, at(1)) {
            Ok(Some(events)) => sent = events.sequence,
            Ok(None) => unreachable!("a message is an entry"),
            Err(full) => break full,
        }
    };
    assert_eq!(full, BufferFull);
    assert!(usize::try_from(sent).expect("small") * (ENTRY_MOST - 200) <= HELD_MOST);
    let after = thread.record(said(&block), sent, at(2)).expect("freed");
    assert_eq!(after.map(|events| events.sequence), Some(sent + 1));
}

#[tokio::test]
async fn a_line_over_its_bound_is_dropped_and_the_next_one_read() {
    let mut reader: &[u8] = b"short\nfar too long\nok";
    assert_eq!(
        next_line(&mut reader, 5).await.expect("read"),
        Line::Whole(b"short".to_vec())
    );
    assert_eq!(
        next_line(&mut reader, 5).await.expect("read"),
        Line::TooLong
    );
    assert_eq!(
        next_line(&mut reader, 5).await.expect("read"),
        Line::Whole(b"ok".to_vec())
    );
    assert_eq!(next_line(&mut reader, 5).await.expect("read"), Line::End);
}

/// A reader that gives its bytes in the parts that the test chose.
struct Parts {
    parts: Vec<Vec<u8>>,
    at: usize,
}

impl tokio::io::AsyncRead for Parts {
    fn poll_read(
        self: std::pin::Pin<&mut Self>,
        _: &mut std::task::Context<'_>,
        out: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        let this = self.get_mut();
        if let Some(part) = this.parts.get(this.at) {
            let room = out.remaining().min(part.len());
            out.put_slice(&part[..room]);
            if room == part.len() {
                this.at += 1;
            } else {
                this.parts[this.at].drain(..room);
            }
        }
        std::task::Poll::Ready(Ok(()))
    }
}

proptest! {
    #[test]
    fn a_line_is_read_whole_or_refused_whatever_the_parts(
        lines in prop::collection::vec(prop::collection::vec(0_u8..=255, 0..40), 0..8),
        cut in 1_usize..17,
        most in 1_usize..30,
    ) {
        let lines: Vec<Vec<u8>> = lines
            .into_iter()
            .map(|line| line.into_iter().filter(|byte| *byte != b'\n').collect())
            .collect();
        let bytes: Vec<u8> = lines.iter().flat_map(|line| line.iter().copied().chain(*b"\n")).collect();
        let parts = bytes.chunks(cut).map(<[u8]>::to_vec).collect();
        let mut reader = tokio::io::BufReader::with_capacity(cut, Parts { parts, at: 0 });
        let runtime = tokio::runtime::Builder::new_current_thread().build().expect("a runtime");
        let mut read = Vec::new();
        runtime.block_on(async {
            loop {
                match next_line(&mut reader, most).await.expect("read") {
                    Line::End => break,
                    line => read.push(line),
                }
            }
        });
        let expected: Vec<Line> = lines
            .into_iter()
            .map(|line| if line.len() <= most { Line::Whole(line) } else { Line::TooLong })
            .collect();
        prop_assert_eq!(read, expected);
    }
}

#[test]
fn k12_7_3_an_ack_counts_only_for_a_sequence_that_the_run_sent() {
    use anima_runner_channel::message::{Egress, Limits, decode_from_hub, from_hub::FromHub};

    use crate::supervisor::runs::{Runs, Surroundings, Taken};

    let run = "0190a000-0000-7000-8000-0000000000a1";
    let frame = serde_json::json!({
        "type": "start", "run": run, "program": "codex", "kind": "bot_run", "access": "full",
        "prompt": "p", "signIn": {"account": "0190a000-0000-7000-8000-00000000acc0", "copy": 1, "form": "login_file", "bytes": "e30="}, "limits": {"seconds": 60}
    });
    let decoded = decode_from_hub(frame.to_string().as_bytes());
    let Ok(FromHub::Start(start)) = decoded else {
        panic!("a start: {decoded:?}")
    };
    let mut record = Runs::new(1, anima_runner_channel::admission::Need::PLACEHOLDER);
    let surroundings = Surroundings {
        egress: Egress::Restricted,
        limits: Some(Limits {
            memory_mib: 8192,
            processors: 2.0,
            host_memory_mib: 16_384,
            host_processors: 4,
            free_disk_mib: 10_000,
        }),
    };
    let Taken::Started { .. } = record.take(&start, surroundings) else {
        panic!("started")
    };
    record.ack(start.run, 3);
    assert_eq!(record.acked(start.run), 0, "nothing was sent");
    record.sent(start.run, 5);
    record.ack(start.run, 4);
    record.ack(start.run, 2);
    assert_eq!(record.acked(start.run), 4, "an older ack changes nothing");
    assert_eq!(record.listed()[0].last_sequence, 5);
}
