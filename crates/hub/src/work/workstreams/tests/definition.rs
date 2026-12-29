//! The rules of what the person writes (WKS-001, WKS-002, WKS-009, WKS-018, WKS-034).

use crate::work::{
    projects::MergeMethod,
    workstreams::{
        Level,
        definition::{Draft, DraftMerge, DraftPiece, check, check_piece, reason_refusal},
        model::Brief,
    },
};

const PROJECT: &str = "0190b000-0000-7000-8000-000000000001";
const REPOSITORY: &str = "0190b000-0000-7000-8000-000000000011";

/// One part of a brief.
type Part = fn(&mut Brief) -> &mut String;

fn draft(level: Level) -> Draft {
    Draft {
        name: "Billing".to_owned(),
        level,
        brief: Brief {
            purpose: "Move the invoices.\nKeep the old numbers.".to_owned(),
            ..Brief::default()
        },
        projects: vec![PROJECT.to_owned()],
        lead: None,
        merges: vec![merge("dev")],
        at_once: None,
        review: true,
        merges_own_checks: false,
        reads_everyone: false,
        confirmed: true,
    }
}

fn merge(branch: &str) -> DraftMerge {
    DraftMerge {
        repository: REPOSITORY.to_owned(),
        branch: branch.to_owned(),
        method: MergeMethod::Squash,
        own_procedure: false,
    }
}

fn piece(waits_for: Vec<String>) -> DraftPiece {
    DraftPiece {
        title: "Move the invoices".to_owned(),
        description: String::new(),
        finish_line: String::new(),
        repository: None,
        waits_for,
    }
}

/// The names of the refused fields.
fn refused(draft: Draft) -> Vec<&'static str> {
    let fields = check(draft).expect_err("a refusal");
    fields.iter().map(|error| error.field).collect()
}

#[test]
fn wks_009_the_limit_is_four_in_full_auto_and_two_below_it() {
    let at_once = |level| check(draft(level)).unwrap().at_once;
    assert_eq!(at_once(Level::FullAuto), 4);
    assert_eq!(at_once(Level::Work), 2);
    assert_eq!(at_once(Level::Propose), 2);
    let chosen = |at_once| Draft {
        at_once: Some(at_once),
        ..draft(Level::Work)
    };
    assert_eq!(check(chosen(500)).unwrap().at_once, 500, "no upper limit");
    assert_eq!(refused(chosen(0)), ["atOnce"]);
}

#[test]
fn wks_034_only_full_auto_needs_a_branch_and_the_confirmation() {
    let open = |level| Draft {
        merges: Vec::new(),
        confirmed: false,
        ..draft(level)
    };
    assert_eq!(refused(open(Level::FullAuto)), ["merges", "confirmed"]);
    assert!(check(open(Level::Work)).is_ok());
    assert!(check(open(Level::Propose)).is_ok());
}

#[test]
fn wks_001_names_and_projects_have_limits() {
    let named = |name: &str| Draft {
        name: name.to_owned(),
        ..draft(Level::Work)
    };
    assert!(
        check(named(&"é".repeat(80))).is_ok(),
        "characters, not bytes"
    );
    for name in ["", "  ", "two\nlines", "zero\u{200b}width", &"x".repeat(81)] {
        assert_eq!(refused(named(name)), ["name"], "{name:?}");
    }
    let on = |projects: Vec<String>| Draft {
        projects,
        ..draft(Level::Work)
    };
    let many = |count: u32| (0..count).map(|n| format!("0190b000-0000-7000-8000-{n:012}"));
    assert!(check(on(many(20).collect())).is_ok());
    assert_eq!(refused(on(Vec::new())), ["projectIds"]);
    assert_eq!(refused(on(many(21).collect())), ["projectIds"]);
    assert_eq!(refused(on(vec![PROJECT.to_owned(); 2])), ["projectIds"]);
    assert_eq!(refused(on(vec!["nope".to_owned()])), ["projectIds"]);
}

#[test]
fn wks_034_a_branch_is_a_git_name_and_unique_for_its_repository() {
    let into = |branches: &[&str]| Draft {
        merges: branches.iter().map(|branch| merge(branch)).collect(),
        ..draft(Level::FullAuto)
    };
    assert!(check(into(&["dev", "release/1.2", "Dev"])).is_ok());
    assert_eq!(refused(into(&["dev", "dev"])), ["merges.branch"]);
    let long = "x".repeat(256);
    for branch in [
        "", "a b", "-x", "a..b", "a/", "/a", "a//b", ".a", "a/.b", "a.lock", "a.", "@", "a@{1}",
        "a~1", "a^", "a:b", "a?", "a*", "a[", "a\\b", "a\nb", &long,
    ] {
        assert_eq!(refused(into(&[branch])), ["merges.branch"], "{branch:?}");
    }
}

#[test]
fn wks_001_one_id_in_two_spellings_is_named_two_times() {
    let bare = PROJECT.replace('-', "");
    for other in [PROJECT.to_ascii_uppercase(), bare, format!("{{{PROJECT}}}")] {
        let twice = vec![PROJECT.to_owned(), other];
        let projects = Draft {
            projects: twice.clone(),
            ..draft(Level::Work)
        };
        assert_eq!(refused(projects), ["projectIds"], "{twice:?}");
        let errors = check_piece(piece(twice)).expect_err("a refusal");
        assert_eq!(errors[0].field, "waitsFor");
    }
}

#[test]
fn wks_034_at_most_50_branches_and_50_waits() {
    let into = |count: u32| Draft {
        merges: (0..count).map(|n| merge(&format!("b{n}"))).collect(),
        ..draft(Level::FullAuto)
    };
    assert!(check(into(50)).is_ok());
    assert_eq!(refused(into(51)), ["merges"]);
    let waits = |count: u32| {
        let ids = (0..count).map(|n| format!("0190b000-0000-7000-8000-{n:012}"));
        check_piece(piece(ids.collect()))
    };
    assert!(waits(50).is_ok());
    assert_eq!(waits(51).expect_err("a refusal")[0].field, "waitsFor");
}

#[test]
fn wks_034_the_name_of_a_branch_holds_no_secret() {
    let leaky = Draft {
        merges: vec![merge("password=hunter2-hunter2")],
        ..draft(Level::FullAuto)
    };
    let errors = check(leaky).expect_err("a refusal");
    assert_eq!(errors[0].field, "merges.branch");
    assert!(
        errors[0].message.contains("password, a key"),
        "{}",
        errors[0]
    );
}

#[test]
fn wks_002_no_text_hides_or_turns_what_the_person_reads() {
    for hidden in [
        "a\u{200b}b",
        "a\u{202e}b",
        "é\u{200f}é",
        "a\u{2028}b",
        "pass\u{200d}word",
    ] {
        let mut brief = draft(Level::Work);
        brief.name = hidden.to_owned();
        brief.brief.open_questions = hidden.to_owned();
        assert_eq!(
            refused(brief),
            ["name", "brief.openQuestions"],
            "{hidden:?}"
        );
        let mut outline = piece(Vec::new());
        outline.title = hidden.to_owned();
        outline.description = hidden.to_owned();
        outline.finish_line = hidden.to_owned();
        assert_eq!(check_piece(outline).expect_err("a refusal").len(), 3);
        assert!(reason_refusal(hidden).is_some());
    }
    let mut shown = draft(Level::Work);
    shown.name = "👩\u{200d}💻 می\u{200c}خواهم".to_owned();
    shown.brief.purpose = "One 👨\u{200d}👩\u{200d}👧\n\ttwo ❤\u{fe0f}\r\n".to_owned();
    assert!(check(shown).is_ok());
}

#[test]
fn wks_002_each_part_of_the_brief_has_8000_characters_and_no_secret() {
    let parts: [(&str, Part); 4] = [
        ("brief.purpose", |brief| &mut brief.purpose),
        ("brief.notPartOfIt", |brief| &mut brief.not_part_of_it),
        ("brief.finishedWhen", |brief| &mut brief.finished_when),
        ("brief.openQuestions", |brief| &mut brief.open_questions),
    ];
    for (field, part) in parts {
        let with = |text: String| {
            let mut draft = draft(Level::Work);
            *part(&mut draft.brief) = text;
            draft
        };
        assert!(check(with("x".repeat(8000))).is_ok(), "{field}");
        assert_eq!(refused(with("x".repeat(8001))), [field]);
        assert_eq!(refused(with("a\u{0}b".to_owned())), [field]);
        let secret = "The database:\npassword=hunter2-hunter2".to_owned();
        let errors = check(with(secret)).expect_err("a refusal");
        assert_eq!(errors[0].field, field);
        assert!(!errors[0].message.contains("hunter2"), "{}", errors[0]);
    }
}

#[test]
fn wks_005_a_piece_has_a_title_of_one_line_and_names_each_wait_one_time() {
    let fields = |draft| -> Vec<&'static str> {
        let errors = check_piece(draft).expect_err("a refusal");
        errors.iter().map(|error| error.field).collect()
    };
    assert!(check_piece(piece(Vec::new())).is_ok());
    let all = DraftPiece {
        title: "x".repeat(121),
        description: "x".repeat(8001),
        finish_line: "x".repeat(2001),
        repository: Some("nope".to_owned()),
        waits_for: vec![PROJECT.to_owned(), PROJECT.to_ascii_uppercase()],
    };
    assert_eq!(
        fields(all),
        [
            "title",
            "description",
            "finishLine",
            "repositoryId",
            "waitsFor"
        ]
    );
}

#[test]
fn wks_023_a_reason_is_short_and_holds_no_secret() {
    assert!(reason_refusal("The numbers are public.").is_none());
    assert!(reason_refusal(&"x".repeat(2001)).is_some());
    assert!(reason_refusal("password=hunter2-hunter2").is_some());
}
