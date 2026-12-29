//! The variables that hold the address of the application itself (HOST-063, task H312): each
//! shipped entry names those of its example file, and the static test refuses a name that is not
//! a variable of the example file of its form.

use super::{entry, text};
use crate::{
    Code, Recipe,
    tests::{COMPOSE, ENTRY, ENVIRONMENT, codes, replaced, sound},
};

const GENERATED: &str = r#""generated": ["NOTES_SECRET"],"#;

/// The fixture with the variable `NOTES_URL` of value `value` in the example and the file, and
/// the member `addresses` of the entry.
fn with_address(addresses: &str, value: &str) -> Recipe {
    let member = format!(r#"{GENERATED} "addresses": {addresses},"#);
    Recipe {
        entry: Some(replaced(ENTRY, GENERATED, &member)),
        compose: Some(replaced(
            COMPOSE,
            "      SECRET: ${NOTES_SECRET}",
            "      SECRET: ${NOTES_SECRET}\n      URL: ${NOTES_URL:-http://localhost:8080}",
        )),
        environment: Some(format!("{ENVIRONMENT}NOTES_URL={value}\n")),
        ..sound()
    }
}

#[test]
fn h312_each_example_value_at_the_machine_is_an_address_of_the_entry() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("entries");
    let mut named = 0;
    for recipe in crate::read(&root).expect("the entries folder is readable") {
        let addresses = entry(&recipe).anima.addresses;
        for line in text(recipe.environment.as_ref()).lines() {
            let Some((name, value)) = line.split_once('=') else {
                continue;
            };
            if value.starts_with("http://localhost") || value.starts_with("http://127.0.0.1") {
                assert!(addresses.contains_key(name), "{}: {name}", recipe.folder);
                named += 1;
            }
        }
    }
    assert!(
        named >= 9,
        "the addresses of the eight entries of task H312"
    );
}

#[test]
fn h312_an_address_of_its_form_passes() {
    for (addresses, value) in [
        (r#"{ "NOTES_URL": "origin" }"#, "http://localhost:8080"),
        (r#"{ "NOTES_URL": "origin" }"#, "https://notes.example.org"),
        (
            r#"{ "NOTES_URL": "origin-slash" }"#,
            "http://127.0.0.1:8080/",
        ),
    ] {
        assert_eq!(codes(&with_address(addresses, value)), [], "{value}");
    }
}

#[test]
fn h312_an_address_that_is_not_a_variable_of_its_form_is_refused() {
    for (addresses, value) in [
        (r#"{ "NOTES_URL": "origin" }"#, "http://localhost:8080/"),
        (
            r#"{ "NOTES_URL": "origin-slash" }"#,
            "http://localhost:8080",
        ),
        (
            r#"{ "NOTES_URL": "origin" }"#,
            "http://localhost:8080/notes",
        ),
        (r#"{ "NOTES_URL": "origin" }"#, "localhost:8080"),
        (r#"{ "NOTES_URL": "origin" }"#, "http://localhost:0"),
        (r#"{ "NOTES_HOST": "origin" }"#, "http://localhost:8080"),
        (r#"{ "NOTES_SECRET": "origin" }"#, "http://localhost:8080"),
    ] {
        assert_eq!(
            codes(&with_address(addresses, value)),
            [Code::AddressesNotPermitted],
            "{addresses} {value}"
        );
    }
    let unused = Recipe {
        compose: Some(COMPOSE.to_owned()),
        ..with_address(r#"{ "NOTES_URL": "origin" }"#, "http://localhost:8080")
    };
    assert_eq!(
        codes(&unused),
        [Code::AddressesNotPermitted],
        "not in the file"
    );
}
