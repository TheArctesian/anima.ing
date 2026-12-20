//! The environment file of an install (task H60): each generated variable gets a new value, and
//! each installable entry passes the Compose rules of a managed apply.

use super::super::{entries, environment::environment_file, install};
use super::person_with_digest;

fn counter() -> impl FnMut(&str) -> String {
    let mut next = 0;
    move |_| {
        next += 1;
        format!("value{next}")
    }
}

#[test]
fn h60_each_generated_variable_gets_a_new_value_and_the_rest_stays() {
    let example = "# The address.\nDOMAIN=http://localhost:8222\nSECRET=\n";
    let generated = vec!["SECRET".to_owned(), "PASSWORD".to_owned()];
    assert_eq!(
        environment_file(example, &generated, counter()),
        "# The address.\nDOMAIN=http://localhost:8222\nSECRET=value1\nPASSWORD=value2\n"
    );
}

#[test]
fn h60_each_installable_entry_passes_the_compose_rules_of_a_managed_apply() {
    for listed in entries() {
        if install(Some(listed), person_with_digest(listed))
            .refusal
            .is_some()
        {
            continue;
        }
        let generated = &listed.entry.anima.generated;
        let environment = environment_file(&listed.environment, generated, counter());
        assert!(
            compose_rules::check_portable(&listed.compose, &environment).is_ok(),
            "{}",
            listed.entry.id
        );
    }
}

#[test]
fn h60_a_comment_that_names_a_generated_variable_is_kept() {
    let generated = vec!["SECRET".to_owned()];
    assert_eq!(
        environment_file("# SECRET=example\n", &generated, counter()),
        "# SECRET=example\nSECRET=value1\n"
    );
}
