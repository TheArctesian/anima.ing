use super::{fixture, ok, path_and_query};
use crate::live::StateFilter;
use crate::live::comments;
use crate::live::issues::{CloseReason, list_parse, list_request, one_parse, one_request};

const REPOSITORY: &str = "sample-org/sample-repo";

#[test]
fn prj_031_the_issue_requests_have_the_documented_paths_and_queries() {
    let list = list_request(REPOSITORY, StateFilter::Closed, 2).unwrap();
    assert_eq!(
        path_and_query(&list),
        "/repos/sample-org/sample-repo/issues?state=closed&sort=updated&direction=desc&per_page=100&page=2"
    );
    let one = one_request(REPOSITORY, 21).unwrap();
    assert_eq!(
        path_and_query(&one),
        "/repos/sample-org/sample-repo/issues/21"
    );
    let thread = comments::request(REPOSITORY, 21, 1).unwrap();
    assert_eq!(
        path_and_query(&thread),
        "/repos/sample-org/sample-repo/issues/21/comments?per_page=100&page=1"
    );
}

#[test]
fn prj_031_state_reason_maps_documented_names_and_everything_else_to_other() {
    let issues = list_parse(&ok(&fixture("live_issues_list.json"))).unwrap();
    assert_eq!(issues[1].close_reason, Some(CloseReason::NotPlanned));
    assert_eq!(issues[2].close_reason, Some(CloseReason::Other));

    for (name, expected) in [
        ("completed", CloseReason::Completed),
        ("not_planned", CloseReason::NotPlanned),
        ("reopened", CloseReason::Reopened),
        ("duplicate", CloseReason::Duplicate),
    ] {
        let mut issue: serde_json::Value =
            serde_json::from_slice(&fixture("live_issues_list.json")).unwrap();
        let mut one = issue[2].take();
        one["state_reason"] = serde_json::json!(name);
        let body = serde_json::to_vec(&one).unwrap();
        assert_eq!(
            one_parse(&ok(&body)).unwrap().close_reason,
            Some(expected),
            "{name}"
        );
    }
}

#[test]
fn th193_one_comment_is_read_again_by_its_id() {
    let request = comments::one_request(REPOSITORY, 9001).unwrap();
    assert_eq!(
        path_and_query(&request),
        "/repos/sample-org/sample-repo/issues/comments/9001"
    );
    let body = fixture("live_issue_comments.json");
    let first = serde_json::from_slice::<Vec<serde_json::Value>>(&body).unwrap()[0].clone();
    let one = comments::one_parse(&ok(&serde_json::to_vec(&first).unwrap())).unwrap();
    assert_eq!(one.id, 9001);
    assert_eq!(one.body, "First reply.");
}
