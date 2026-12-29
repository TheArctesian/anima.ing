use serde_json::{Value as Json, json};

use super::{Answer, Request, requests};
use crate::drive::{
    Answer as ProgramAnswer, ProgramRequestId, Question, Request as ProgramRequest, RequestKind,
};

fn command() -> ProgramRequest {
    ProgramRequest {
        id: ProgramRequestId::Number(1),
        kind: RequestKind::Command,
        tool: "Bash".to_owned(),
        subject: "cargo test".to_owned(),
        diff: None,
        input: json!({"command": "cargo test"}),
        session_rules: vec!["cargo test *".to_owned()],
        offered: vec![json!({"ruleContent": "cargo test *"})],
        questions: Vec::new(),
    }
}

fn questions() -> ProgramRequest {
    let question = |key: &str, many| Question {
        key: key.to_owned(),
        header: None,
        text: format!("Which {key}?"),
        choices: vec!["Red".to_owned(), "Blue".to_owned()],
        many,
    };
    ProgramRequest {
        kind: RequestKind::Question,
        subject: "Colours".to_owned(),
        session_rules: Vec::new(),
        offered: Vec::new(),
        questions: vec![question("one", false), question("several", true)],
        ..command()
    }
}

fn answered(request: &ProgramRequest, answer: Json) -> Option<ProgramAnswer> {
    serde_json::from_value::<Answer>(answer)
        .ok()?
        .for_program(request)
}

/// The daemon keeps a digest of these bytes across an update of itself.
#[test]
fn k10_an_offered_request_keeps_its_bytes() {
    let bytes = |request: &ProgramRequest| {
        serde_json::to_string(&Request::of_program("r1".to_owned(), request).expect("offered"))
            .expect("JSON")
    };
    assert_eq!(
        bytes(&command()),
        r#"{"kind":"approval","id":"r1","subject":"cargo test","details":"cargo test","decisions":["allow_once","decline","allow_session"],"rules":[{"selector":"s0","label":"cargo test *"}]}"#
    );
    let mut one = questions();
    one.questions.truncate(1);
    assert_eq!(
        bytes(&one),
        r#"{"kind":"question","id":"r1","subject":"Colours","questions":[{"key":"one","text":"Which one?","choices":[{"id":"c0","label":"Red"},{"id":"c1","label":"Blue"}],"many":false,"freeText":false}]}"#
    );
}

#[test]
fn k10_a_request_that_would_void_the_whole_offer_is_left_out() {
    let left_out = [
        ProgramRequest {
            subject: String::new(),
            ..command()
        },
        ProgramRequest {
            kind: RequestKind::FileChange,
            diff: Some(String::new()),
            ..command()
        },
        ProgramRequest {
            kind: RequestKind::Tool,
            input: Json::Null,
            ..command()
        },
        ProgramRequest {
            questions: Vec::new(),
            ..questions()
        },
        ProgramRequest {
            kind: RequestKind::FileChange,
            diff: Some("+\0".to_owned()),
            ..command()
        },
        ProgramRequest {
            session_rules: vec!["cargo\0*".to_owned()],
            ..command()
        },
        ProgramRequest {
            subject: "x".repeat(16 * 1024),
            ..command()
        },
    ];
    for request in left_out {
        assert!(
            Request::of_program("r1".to_owned(), &request).is_none(),
            "{:?} with a subject of {} bytes",
            request.kind,
            request.subject.len()
        );
    }
}

#[test]
fn k10_a_question_that_the_hub_refuses_is_left_out_with_its_request() {
    let offered = |change: &dyn Fn(&mut Question)| {
        let mut request = questions();
        change(&mut request.questions[0]);
        Request::of_program("r1".to_owned(), &request).is_some()
    };
    assert!(offered(&|question| question.key = "k".repeat(256)));
    assert!(!offered(&|question| question.key = "k".repeat(257)));
    assert!(!offered(&|question| question.key = String::new()));
    assert!(!offered(&|question| question.key = "a\nb".to_owned()));
    assert!(!offered(&|question| question.key = "several".to_owned()));
    assert!(!offered(&|question| question.text = String::new()));
    assert!(!offered(&|question| question.text = "a\0".to_owned()));
    assert!(!offered(&|question| question.choices[0] = "a\0".to_owned()));
    assert!(!offered(&|question| question.choices.clear()));
}

#[test]
fn k10_an_approval_takes_only_an_offered_decision_with_its_own_selector() {
    let approval = |decision: &str| json!({"kind": "approval", "decision": decision});
    let session = |selector: Json| json!({"kind": "approval", "decision": "allow_session", "selector": selector});
    assert_eq!(
        answered(&command(), approval("allow_once")),
        Some(ProgramAnswer::Allow)
    );
    assert_eq!(
        answered(&command(), session(json!("s0"))),
        Some(ProgramAnswer::AllowForSession { rule: 0 })
    );
    assert_eq!(answered(&command(), session(json!("s1"))), None);
    assert_eq!(answered(&command(), session(json!("s00"))), None);
    assert_eq!(answered(&command(), approval("allow_session")), None);
    assert_eq!(
        answered(
            &command(),
            json!({"kind": "approval", "decision": "allow_once", "selector": "s0"})
        ),
        None,
        "an extra selector"
    );
    assert_eq!(answered(&questions(), approval("allow_once")), None);
}

#[test]
fn k10_a_question_takes_one_fitting_selection_for_each_key() {
    let choice = |id: &str| json!({"kind": "choice", "id": id});
    let select = |key: &str, values: Vec<Json>| json!({"key": key, "values": values});
    let answer = |answers: Vec<Json>| {
        answered(
            &questions(),
            json!({"kind": "question", "answers": answers}),
        )
    };
    let several = || select("several", vec![choice("c0"), choice("c1")]);
    let pair = |key: &str, label: &str| (key.to_owned(), label.to_owned());
    assert_eq!(
        answer(vec![select("one", vec![choice("c1")]), several()]),
        Some(ProgramAnswer::Choose {
            answers: vec![
                pair("one", "Blue"),
                pair("several", "Red"),
                pair("several", "Blue")
            ]
        })
    );
    assert_eq!(answer(vec![several()]), None, "a question with no answer");
    assert_eq!(
        answer(vec![
            select("one", vec![choice("c0"), choice("c1")]),
            several()
        ]),
        None,
        "two choices where one is permitted"
    );
    assert_eq!(
        answer(vec![
            select("one", vec![json!({"kind": "free_text", "text": "Green"})]),
            several()
        ]),
        None,
        "a free text that no question offers"
    );
}

/// A request whose form in an offer has a little more than `bytes` bytes.
fn change_of(bytes: usize) -> ProgramRequest {
    ProgramRequest {
        kind: RequestKind::FileChange,
        diff: Some("+".repeat(bytes)),
        ..command()
    }
}

fn ids_offered(open: &[ProgramRequest]) -> Vec<String> {
    let open = open.iter().enumerate();
    let offered = requests(open.map(|(at, request)| (at.to_string(), request)));
    offered.iter().map(|one| one.id().to_owned()).collect()
}

#[test]
fn k10_requests_over_the_room_of_an_offer_wait_for_an_earlier_one() {
    let large = || change_of(15 * 1024);
    let mut open = vec![large(), large(), large(), large(), command()];
    assert_eq!(
        ids_offered(&open),
        ["0", "1", "2"],
        "a small one does not pass the one that waits"
    );
    open.remove(0);
    assert_eq!(ids_offered(&open), ["0", "1", "2", "3"]);
}

#[test]
fn k10_a_request_that_no_offer_can_show_holds_up_no_other() {
    assert_eq!(
        ids_offered(&[change_of(16 * 1024), command()]),
        ["1"],
        "the first one is over the bound of one request"
    );
}
