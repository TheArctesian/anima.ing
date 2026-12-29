use super::fake::{Fake, credentials};
use crate::{Provider, ProviderError, open};

#[test]
fn cvm_030_a_provider_is_found_by_its_key_only() {
    for provider in Provider::ALL {
        assert_eq!(Provider::from_key(provider.key()), Some(provider));
        assert!(provider.fields().iter().any(|field| field.secret));
    }
    assert_eq!(Provider::from_key("Hetzner"), None);
}

#[test]
fn cvm_030_a_missing_or_broken_value_is_refused_by_its_field_and_not_shown() {
    let fake = Fake::default();
    for values in [vec![], vec![("token", " ")], vec![("token", "se cret\n")]] {
        let refused = open(Provider::Hetzner, credentials(&values), &fake).err();
        let text = refused.expect("a refusal").to_string();
        assert!(
            text.starts_with("token: ") && !text.contains("cret"),
            "{text}"
        );
    }
    assert!(fake.asked().is_empty());
}

#[test]
fn the_words_of_a_provider_are_one_clean_line() {
    let long = format!("no\u{1b}[31m\r\nroom {}", "x".repeat(1000));
    let ProviderError::Refused(words) = ProviderError::of(422, Some(&long)) else {
        panic!("not a refusal");
    };
    assert!(words.starts_with("no [31m room x") && words.len() <= 300);
}
