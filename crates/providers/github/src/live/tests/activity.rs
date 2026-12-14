use chrono::{DateTime, Utc};
use proptest::prelude::*;
use serde_json::json;

use super::{ok, path_and_query};
use crate::live::activity::{
    Account, Thread, comments_parse, comments_request, failed_runs_parse, failed_runs_request,
    labels_parse, labels_request, opened_parse, opened_request, pulls_parse, pulls_request,
};

const REPOSITORY: &str = "sample-org/sample-repo";

fn at(text: &str) -> DateTime<Utc> {
    text.parse().unwrap()
}

#[test]
fn thr_267_the_reads_have_the_documented_paths_and_queries() {
    let since = at("2030-05-01T10:00:00.250Z");
    assert_eq!(
        path_and_query(&comments_request(REPOSITORY, since).unwrap()),
        "/repos/sample-org/sample-repo/issues/comments?sort=updated&direction=asc\
         &since=2030-05-01T10:00:00Z&per_page=100&page=1"
    );
    assert_eq!(
        path_and_query(&opened_request(REPOSITORY, since).unwrap()),
        "/repos/sample-org/sample-repo/issues?state=all&sort=updated&direction=asc\
         &since=2030-05-01T10:00:00Z&per_page=100&page=1"
    );
    assert_eq!(
        path_and_query(&labels_request(REPOSITORY).unwrap()),
        "/repos/sample-org/sample-repo/issues/events?per_page=100&page=1"
    );
    assert_eq!(
        path_and_query(&failed_runs_request(REPOSITORY).unwrap()),
        "/repos/sample-org/sample-repo/actions/runs?status=failure&per_page=100&page=1"
    );
    assert!(comments_request("not a name/../x", since).is_err());
}

#[test]
fn thr_268_a_comment_carries_the_numeric_account_and_its_thread() {
    let body = json!([
        { "id": 11, "user": { "id": 501, "login": "octo" }, "body": "@anima-fix go",
          "issue_url": "https://api.github.com/repos/o/r/issues/3",
          "html_url": "https://github.com/o/r/issues/3#issuecomment-11",
          "created_at": "2030-05-01T10:00:00Z", "updated_at": "2030-05-01T10:00:00Z" },
        { "id": 12, "user": null, "body": null,
          "issue_url": "https://api.github.com/repos/o/r/issues/12",
          "html_url": "https://github.com/o/r/pull/12#issuecomment-12",
          "created_at": "2030-05-01T10:00:00Z", "updated_at": "2030-05-01T10:01:00Z" }
    ])
    .to_string();
    let comments = comments_parse(&ok(body.as_bytes())).unwrap();
    assert_eq!(comments[0].on, Thread::Issue(3));
    assert_eq!(comments[0].author.id, Some(501));
    assert_eq!(comments[0].author.login.as_deref(), Some("octo"));
    assert_eq!(comments[1].on, Thread::Pull(12));
    assert_eq!(
        comments[1].author,
        Account {
            id: None,
            login: None
        }
    );
    assert_eq!(comments[1].body, "");
}

#[test]
fn thr_267_a_comment_whose_issue_has_no_number_is_unreadable() {
    let body = json!([{ "id": 1, "user": null, "body": "x",
        "issue_url": "https://api.github.com/repos/o/r/issues/abc",
        "html_url": "https://github.com/o/r/issues/abc",
        "created_at": "2030-05-01T10:00:00Z", "updated_at": "2030-05-01T10:00:00Z" }])
    .to_string();
    assert!(comments_parse(&ok(body.as_bytes())).is_err());
}

#[test]
fn thr_267_an_opened_pull_request_is_told_from_an_issue() {
    let body = json!([
        { "id": 900, "number": 4, "user": { "id": 7, "login": "a" }, "body": "text",
          "created_at": "2030-05-01T10:00:00Z", "updated_at": "2030-05-01T10:00:00Z" },
        { "id": 901, "number": 5, "user": { "id": 8, "login": "b" }, "body": null,
          "pull_request": { "url": "x" },
          "created_at": "2030-05-01T10:00:00Z", "updated_at": "2030-05-01T10:00:00Z" }
    ])
    .to_string();
    let opened = opened_parse(&ok(body.as_bytes())).unwrap();
    assert_eq!(opened[0].on, Thread::Issue(4));
    assert_eq!(opened[1].on, Thread::Pull(5));
    assert_eq!(opened[1].author.id, Some(8));
}

#[test]
fn thr_267_only_labeled_events_with_a_label_and_an_issue_count() {
    let body = json!([
        { "id": 1, "event": "labeled", "actor": { "id": 5, "login": "x" },
          "label": { "name": "anima-fix" }, "issue": { "number": 9 },
          "created_at": "2030-05-01T10:00:00Z" },
        { "id": 2, "event": "unlabeled", "actor": { "id": 5, "login": "x" },
          "label": { "name": "anima-fix" }, "issue": { "number": 9 },
          "created_at": "2030-05-01T10:00:00Z" },
        { "id": 3, "event": "labeled", "actor": { "id": 5 }, "label": null,
          "issue": { "number": 9 }, "created_at": "2030-05-01T10:00:00Z" },
        { "id": 4, "event": "labeled", "actor": null, "label": { "name": "anima-fix" },
          "issue": { "number": 10, "pull_request": {} }, "created_at": "2030-05-01T10:00:00Z" }
    ])
    .to_string();
    let labeled = labels_parse(&ok(body.as_bytes())).unwrap();
    let ids: Vec<u64> = labeled.iter().map(|event| event.id).collect();
    assert_eq!(ids, [1, 4]);
    assert_eq!(labeled[0].actor.id, Some(5));
    assert_eq!(labeled[1].on, Thread::Pull(10));
    assert_eq!(labeled[1].actor.id, None);
}

#[test]
fn thr_268_a_failed_run_names_the_account_that_started_the_attempt() {
    let body = json!({ "workflow_runs": [
        { "id": 70, "run_attempt": 2, "conclusion": "failure",
          "repository": { "id": 1 }, "head_repository": { "id": 1 },
          "actor": { "id": 10, "login": "first" }, "triggering_actor": { "id": 11, "login": "again" },
          "created_at": "2030-05-01T10:00:00Z", "updated_at": "2030-05-01T10:05:00Z" },
        { "id": 71, "conclusion": "failure", "repository": { "id": 1 }, "head_repository": null,
          "actor": { "id": 10, "login": "first" },
          "created_at": "2030-05-01T10:00:00Z", "updated_at": "2030-05-01T10:05:00Z" },
        { "id": 72, "conclusion": "success", "repository": { "id": 1 },
          "head_repository": { "id": 1 }, "actor": { "id": 10 },
          "created_at": "2030-05-01T10:00:00Z", "updated_at": "2030-05-01T10:05:00Z" }
    ]})
    .to_string();
    let runs = failed_runs_parse(&ok(body.as_bytes())).unwrap();
    assert_eq!(runs.len(), 2, "a success is never a failed run");
    assert_eq!(runs[0].attempt, 2);
    assert_eq!(runs[0].started_by.id, Some(11));
    assert_eq!(runs[1].attempt, 1);
    assert_eq!(runs[1].started_by.id, Some(10));
    assert_eq!(runs[1].head_repository, None);
}

#[test]
fn thr_294_the_pulls_read_asks_for_the_newest_opened_in_each_state() {
    assert_eq!(
        path_and_query(&pulls_request(REPOSITORY).unwrap()),
        "/repos/sample-org/sample-repo/pulls?state=all&sort=created&direction=desc\
         &per_page=100&page=1"
    );
    assert!(pulls_request("not a name/../x").is_err());
}

#[test]
fn thr_294_a_pull_request_names_the_repositories_of_its_two_sides() {
    let body = json!([
        { "number": 4, "title": "t", "head": { "ref": "a", "repo": { "id": 1 } },
          "base": { "ref": "main", "repo": { "id": 1 } } },
        { "number": 5, "head": { "repo": { "id": 2 } }, "base": { "repo": { "id": 1 } } },
        { "number": 6, "head": { "repo": null }, "base": { "repo": { "id": 1 } } }
    ])
    .to_string();
    let pulls = pulls_parse(&ok(body.as_bytes())).unwrap();
    let sides: Vec<_> = (pulls.iter())
        .map(|p| (p.number, p.head_repository, p.base_repository))
        .collect();
    assert_eq!(
        sides,
        [
            (4, Some(1), Some(1)),
            (5, Some(2), Some(1)),
            (6, None, Some(1))
        ]
    );
}

#[test]
fn thr_294_a_pull_request_with_no_sides_is_unreadable() {
    let body = json!([{ "number": 4 }]).to_string();
    assert!(pulls_parse(&ok(body.as_bytes())).is_err());
}

proptest! {
    /// Any body that GitHub (or a man in the middle) sends is a list of sides or an error, never a
    /// panic.
    #[test]
    fn thr_294_the_pulls_parser_never_panics(body in proptest::collection::vec(any::<u8>(), 0..512)) {
        let _ = pulls_parse(&ok(&body));
    }

    /// Each number and each repository ID of a well-formed list comes through as GitHub sent it.
    #[test]
    fn thr_294_the_pulls_parser_keeps_each_number_and_side(
        rows in proptest::collection::vec((any::<u64>(), proptest::option::of(any::<u64>()), any::<u64>()), 0..20)
    ) {
        let list: Vec<_> = (rows.iter())
            .map(|(number, head, base)| json!({ "number": number,
                "head": { "repo": head.map(|id| json!({ "id": id })) },
                "base": { "repo": { "id": base } } }))
            .collect();
        let pulls = pulls_parse(&ok(json!(list).to_string().as_bytes())).unwrap();
        let back: Vec<_> = (pulls.iter())
            .map(|p| (p.number, p.head_repository, p.base_repository.unwrap()))
            .collect();
        prop_assert_eq!(back, rows);
    }
}
