use super::{Plan, plan};

#[test]
fn a_partial_archive_continues_only_from_the_exact_byte_it_asked_for() {
    assert_eq!(
        plan(400, 1000, 206, Some("bytes 400-999/1000")),
        Plan::Append
    );
    for range in [
        "bytes 0-999/1000",
        "bytes 401-999/1000",
        "bytes 400-998/1000",
        "bytes 400-999/1001",
        "bytes 400-999/*",
        "bytes */1000",
        "bytes 400-999/1000 ",
        "bytes +400-999/1000",
        "bytes 400-1000/1000",
        "items 400-999/1000",
        "",
    ] {
        assert_eq!(plan(400, 1000, 206, Some(range)), Plan::Refuse, "{range}");
    }
    assert_eq!(plan(400, 1000, 206, None), Plan::Refuse);
}

#[test]
fn a_server_that_ignores_the_range_restarts_the_archive_from_zero() {
    assert_eq!(plan(400, 1000, 200, None), Plan::Restart);
    assert_eq!(plan(0, 1000, 200, None), Plan::Append);
}

#[test]
fn any_other_answer_drops_the_kept_bytes() {
    for status in [204, 301, 404, 416, 500] {
        assert_eq!(plan(400, 1000, status, None), Plan::Refuse, "{status}");
    }
    assert_eq!(
        plan(0, 1000, 206, Some("bytes 0-999/1000")),
        Plan::Refuse,
        "a part was not asked for"
    );
}

#[test]
fn lengths_at_the_edge_of_64_bits_are_parsed_without_overflow() {
    let max = u64::MAX;
    let header = format!("bytes {}-{}/{max}", max - 2, max - 1);
    assert_eq!(plan(max - 2, max, 206, Some(&header)), Plan::Append);
    assert_eq!(
        plan(1, 2, 206, Some("bytes 1-1/99999999999999999999999")),
        Plan::Refuse
    );
}

/// An independent reading of a range header: three decimal numbers in the fixed layout.
fn oracle(header: &str) -> Option<(u128, u128, u128)> {
    let rest = header.strip_prefix("bytes ")?;
    let (range, length) = rest.split_once('/')?;
    let (first, last) = range.split_once('-')?;
    let digits = |text: &str| {
        (!text.is_empty() && text.bytes().all(|c| c.is_ascii_digit()))
            .then(|| text.parse::<u128>().ok())
            .flatten()
    };
    Some((digits(first)?, digits(last)?, digits(length)?))
}

#[test]
fn random_and_mutated_headers_never_continue_an_archive_they_do_not_describe() {
    let alphabet = b"bytes 0123456789-/+*, \t";
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for round in 0..20_000 {
        let kept = next() % 2000;
        let total = kept + 1 + next() % 2000;
        let header = if round % 2 == 0 {
            let mut bytes = format!("bytes {kept}-{}/{total}", total - 1).into_bytes();
            let at = usize::try_from(next()).unwrap() % bytes.len();
            bytes[at] = alphabet[usize::try_from(next()).unwrap() % alphabet.len()];
            String::from_utf8(bytes).unwrap()
        } else {
            let length = usize::try_from(next() % 32).unwrap();
            (0..length)
                .map(|_| char::from(alphabet[usize::try_from(next()).unwrap() % alphabet.len()]))
                .collect()
        };
        if plan(kept, total, 206, Some(&header)) == Plan::Append {
            assert_eq!(
                oracle(&header),
                Some((u128::from(kept), u128::from(total - 1), u128::from(total))),
                "{header:?}"
            );
        }
    }
}
