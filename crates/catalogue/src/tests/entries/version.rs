//! The version of an entry is the tag of its main image (HOST-073, task H325): the image of the
//! service that `main` names, or else of the service of the test.

use crate::{
    Code,
    tests::{codes, with_entry},
};

const TAG: &str = r#""tag": "1.2.3""#;

#[test]
fn h325_a_tag_that_names_the_version_passes() {
    for tag in [
        "1.2.3",
        "v1.2.3",
        "1.2.3-alpine",
        "slim-v1.2.3",
        "cpu-1.2.3",
    ] {
        let recipe = with_entry(TAG, &format!(r#""tag": "{tag}""#));
        assert_eq!(codes(&recipe), [], "{tag}");
    }
    let main = with_entry(r#""revision": 1,"#, r#""revision": 1, "main": "notes","#);
    assert_eq!(codes(&main), []);
}

#[test]
fn h325_a_tag_of_a_different_version_or_a_main_of_no_service_is_refused() {
    for tag in ["1.2.4", "1.2.30", "11.2.3", "1.2", "latest"] {
        let recipe = with_entry(TAG, &format!(r#""tag": "{tag}""#));
        assert_eq!(codes(&recipe), [Code::VersionNotMatched], "{tag}");
    }
    let main = with_entry(r#""revision": 1,"#, r#""revision": 1, "main": "other","#);
    assert_eq!(codes(&main), [Code::VersionNotMatched]);
}
