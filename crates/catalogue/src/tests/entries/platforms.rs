//! The processor types of each pinned image (HOST-064, task H314): the static test refuses a
//! list that is missing, empty, repeated or not of the form `os/architecture[/variant]`.

use crate::{
    Code,
    tests::{codes, with_entry},
};

const PLATFORMS: &str = r#""platforms": ["linux/amd64", "linux/arm64"]"#;

#[test]
fn h314_platforms_as_a_registry_gives_them_pass() {
    for platforms in [
        r#"["linux/amd64"]"#,
        r#"["linux/arm/v7", "linux/arm64", "linux/ppc64le"]"#,
        r#"["linux/amd64", "windows/amd64"]"#,
    ] {
        let recipe = with_entry(PLATFORMS, &format!(r#""platforms": {platforms}"#));
        assert_eq!(codes(&recipe), [], "{platforms}");
    }
}

#[test]
fn h314_platforms_that_are_missing_or_not_well_formed_are_refused() {
    for platforms in [
        "[]",
        r#"["linux"]"#,
        r#"["Linux/AMD64"]"#,
        r#"["linux/ amd64"]"#,
        r#"["linux/arm/v7/x"]"#,
        r#"["linux/amd64", "linux/amd64"]"#,
    ] {
        let recipe = with_entry(PLATFORMS, &format!(r#""platforms": {platforms}"#));
        assert_eq!(codes(&recipe), [Code::PlatformsNotDescribed], "{platforms}");
    }
    let missing = with_entry(&format!(",\n        {PLATFORMS}"), "");
    assert_eq!(codes(&missing), [Code::PlatformsNotDescribed]);
}
