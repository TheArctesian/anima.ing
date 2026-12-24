//! What an offer holds: the cap on the open requests, and the size of its frame.

use agent_threads::drive::{DriveEvent, ProgramRequestId};
use anima_runner_channel::message::{
    Program,
    from_runner::{FromRunner, Offer},
};
use serde_json::{Value, json};

use super::super::control::{Control, OPEN_MOST};
use super::{PROCESS, command_request, refused};

/// Security read of TH210: a request over the cap of the offer is declined at once, so that the
/// program does not wait for an answer that no person can give.
#[test]
fn th210_a_request_over_the_cap_of_the_offer_is_declined() {
    let mut control = Control::new(Program::ClaudeCode, PROCESS);
    for open in 0..OPEN_MOST {
        let mut request = command_request();
        request.id = ProgramRequestId::Text(format!("req-{open}"));
        assert_eq!(
            control.heard(&DriveEvent::Request(request)),
            Vec::<String>::new()
        );
    }
    let mut over = command_request();
    over.id = ProgramRequestId::Text("req-over".to_owned());
    let declined = control.heard(&DriveEvent::Request(over));
    assert_eq!(declined.len(), 1, "one line declines the request");
    let line: Value = serde_json::from_str(&declined[0]).expect("a JSON line");
    assert!(line.to_string().contains("req-over"), "{line}");
    assert!(line.to_string().contains("deny"), "{line}");
    let offer = control.changed().expect("an offer");
    assert_eq!(offer["requests"].as_array().map(Vec::len), Some(OPEN_MOST));
}

/// The hub refuses a whole offer over the limit of its frame, and the person then sees no request.
#[test]
fn k12_an_offer_of_many_large_requests_fits_its_frame_and_shows_each_in_its_turn() {
    let mut control = Control::new(Program::ClaudeCode, PROCESS);
    for open in 0..OPEN_MOST {
        let mut request = command_request();
        request.id = ProgramRequestId::Text(format!("req-{open}"));
        request.subject = "\"".repeat(3 * 1024);
        control.heard(&DriveEvent::Request(request));
    }
    let allow = |offer: &Value, request: &str| {
        json!({"kind": "answer", "process": offer["process"], "revision": offer["revision"],
            "request": request, "answer": {"kind": "approval", "decision": "allow_once"}})
    };
    for turn in 1..=OPEN_MOST {
        let offer = control.changed().expect("a changed offer");
        let frame = FromRunner::Offer(Offer {
            run: PROCESS,
            offer: offer.clone(),
        });
        assert!(frame.encode().is_ok(), "the frame of offer {turn}");
        let shown = offer["requests"].as_array().expect("requests");
        assert_eq!(shown[0]["id"], format!("r{turn}"));
        if shown.len() <= OPEN_MOST - turn {
            let waits = format!("r{}", turn + shown.len());
            let early = control.command(allow(&offer, &waits));
            assert_eq!(refused(&early), Some("request_unknown"), "{waits}");
        }
        let answered = control.command(allow(&offer, &format!("r{turn}")));
        assert_eq!(answered.result, Ok(()));
    }
}
