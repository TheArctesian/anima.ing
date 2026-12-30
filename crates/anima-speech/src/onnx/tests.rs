use std::io::Cursor;

use super::*;

/// A field with bytes; each length here is under 128.
fn part(number: u8, inside: &[u8]) -> Vec<u8> {
    let length = u8::try_from(inside.len()).expect("a short part");
    assert!(length < 128 && number < 16);
    [&[number << 3 | 2, length], inside].concat()
}

fn read(bytes: Vec<u8>) -> Result<(), Refused> {
    check(Cursor::new(bytes))
}

fn node(domain: &str) -> Vec<u8> {
    part(1, &part(7, domain.as_bytes()))
}

#[test]
fn a_model_with_built_in_operators_and_its_own_weights_reads() {
    let weights = part(5, &part(9, &[1, 2, 3]));
    let graph = [node(""), node("com.microsoft"), weights].concat();
    let sets = part(8, &part(1, b"ai.onnx"));
    assert_eq!(read([sets, part(7, &graph)].concat()), Ok(()));
}

#[test]
fn an_operator_of_a_different_library_is_refused_also_in_an_inner_graph() {
    assert_eq!(read(part(7, &node("custom"))), Err(Refused::Operator));
    let inner = part(1, &part(5, &part(6, &node("custom"))));
    assert_eq!(read(part(7, &inner)), Err(Refused::Operator));
    assert_eq!(read(part(8, &part(1, b"custom"))), Err(Refused::Operator));
}

#[test]
fn weights_in_a_different_file_are_refused() {
    let named = part(5, &part(13, b"x"));
    assert_eq!(read(part(7, &named)), Err(Refused::ExternalFile));
    let placed = part(5, &[14 << 3, 1]);
    assert_eq!(read(part(7, &placed)), Err(Refused::ExternalFile));
}

#[test]
fn a_file_that_ends_early_or_goes_too_deep_is_refused() {
    assert_eq!(read(vec![7 << 3 | 2, 100, 1]), Err(Refused::Unreadable));
    assert_eq!(read(b"GGUF".to_vec()), Err(Refused::Unreadable));
}
