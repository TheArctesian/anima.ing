use super::{ok, path_and_query};
use crate::live::{commits, refs};

const REPOSITORY: &str = "sample-org/sample-repo";

#[test]
fn prj_031_the_history_requests_have_the_documented_paths_and_queries() {
    let default = commits::list_request(REPOSITORY, None, 1).unwrap();
    assert_eq!(
        path_and_query(&default),
        "/repos/sample-org/sample-repo/commits?per_page=100&page=1"
    );
    let branch = commits::list_request(REPOSITORY, Some("feature/widget"), 3).unwrap();
    assert_eq!(
        path_and_query(&branch),
        "/repos/sample-org/sample-repo/commits?sha=feature/widget&per_page=100&page=3"
    );
    let sha = "ab".repeat(20);
    let pinned = commits::list_request(REPOSITORY, Some(&sha), 0).unwrap();
    assert_eq!(
        path_and_query(&pinned),
        format!("/repos/sample-org/sample-repo/commits?sha={sha}&per_page=100&page=1")
    );
    assert_eq!(
        path_and_query(&refs::branches_request(REPOSITORY, 2).unwrap()),
        "/repos/sample-org/sample-repo/branches?per_page=100&page=2"
    );
    assert_eq!(
        path_and_query(&refs::releases_request(REPOSITORY, 1).unwrap()),
        "/repos/sample-org/sample-repo/releases?per_page=100&page=1"
    );
}

#[test]
fn prj_031_a_history_list_that_is_not_ok_or_not_a_list_is_a_problem() {
    let wrong = ok(b"{\"unexpected\": true}");
    assert_eq!(
        commits::list_parse(&wrong).unwrap_err().code,
        "reply_unreadable"
    );
    assert_eq!(
        refs::branches_parse(&wrong).unwrap_err().code,
        "reply_unreadable"
    );
    assert_eq!(
        refs::releases_parse(&wrong).unwrap_err().code,
        "reply_unreadable"
    );
    let missing = source_exchange::Response {
        link: None,
        status: 404,
        body: source_exchange::Body::Read(b"{}"),
    };
    assert_eq!(
        commits::list_parse(&missing).unwrap_err().code,
        "unexpected_status"
    );
}

#[test]
fn host_039_a_comparison_reads_only_its_status_and_takes_only_commits() {
    use crate::live::commits::{Ancestry, compare_parse, compare_request};
    let base = "a".repeat(40);
    let head = "b".repeat(40);
    let request = compare_request("acme/app", &base, &head).unwrap();
    assert_eq!(
        path_and_query(&request),
        format!("/repos/acme/app/compare/{base}...{head}?per_page=1")
    );
    for refused in ["main", "../x", &"A".repeat(40)] {
        assert!(
            compare_request("acme/app", &base, refused).is_err(),
            "{refused}"
        );
    }
    for (status, ancestry) in [
        ("ahead", Ancestry::Ahead),
        ("identical", Ancestry::Identical),
        ("behind", Ancestry::Rewritten),
        ("diverged", Ancestry::Rewritten),
    ] {
        let body = format!(r#"{{"status":"{status}","ahead_by":1}}"#);
        assert_eq!(compare_parse(&ok(body.as_bytes())).unwrap(), ancestry);
    }
}

#[test]
fn host_039_the_head_of_a_branch_is_one_commit() {
    let request = crate::live::commits::head_request("acme/app", "main").unwrap();
    assert_eq!(
        path_and_query(&request),
        "/repos/acme/app/commits?sha=main&per_page=1"
    );
}
