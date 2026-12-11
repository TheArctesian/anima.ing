use super::{ok, path_and_query};
use crate::live::compare::{Comparison, compare_parse, compare_request};

const REPOSITORY: &str = "sample-org/sample-repo";
const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

#[test]
fn bld_041_the_comparison_asks_for_a_page_with_no_files() {
    let request = compare_request(REPOSITORY, "main", SHA).unwrap();

    assert_eq!(
        path_and_query(&request),
        format!("/repos/sample-org/sample-repo/compare/main...{SHA}?per_page=1&page=2")
    );
    let nested = compare_request(REPOSITORY, "release/one", SHA).unwrap();
    assert!(
        nested
            .path
            .ends_with(&format!("/compare/release/one...{SHA}"))
    );
}

#[test]
fn bld_041_the_comparison_refuses_a_short_sha_and_an_unusable_branch() {
    assert!(compare_request(REPOSITORY, "main", "0123abc").is_err());
    assert!(compare_request(REPOSITORY, "main", &"g".repeat(40)).is_err());
    assert!(compare_request(REPOSITORY, "a..b", SHA).is_err());
    assert!(compare_request(REPOSITORY, "-main", SHA).is_err());
    assert!(compare_request(REPOSITORY, "ma in", SHA).is_err());
}

#[test]
fn bld_041_only_behind_and_identical_make_the_head_an_ancestor() {
    let read = |status: &str| {
        let body = format!(r#"{{"status":"{status}","ahead_by":0,"behind_by":3}}"#);
        compare_parse(&ok(body.as_bytes())).unwrap()
    };

    assert_eq!(read("behind"), Comparison::Behind);
    assert!(read("behind").head_is_ancestor());
    assert!(read("identical").head_is_ancestor());
    assert!(!read("ahead").head_is_ancestor());
    assert!(!read("diverged").head_is_ancestor());
    assert_eq!(read("sideways"), Comparison::Other);
    assert!(!read("sideways").head_is_ancestor());
    assert!(compare_parse(&ok(b"{}")).is_err());
}
