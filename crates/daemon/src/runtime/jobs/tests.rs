use daemon_core::wire::LogPart;

use super::lines::{Log, MAX_PART_BYTES, clean};

#[test]
fn k10_7_a_line_of_a_job_loses_its_controls_its_turns_and_each_hidden_value() {
    let line = "run\u{1b}[31m \u{202e}evil\u{2066} token=abcdefgh1234 jit=SECRETJITCONFIGVALUE";
    let cleaned = clean(line, &["SECRETJITCONFIGVALUE", "abcdefgh1234"]);
    assert!(cleaned.ends_with('\n'));
    assert!(
        !cleaned.contains('\u{1b}')
            && !cleaned.contains('\u{202e}')
            && !cleaned.contains('\u{2066}')
    );
    assert!(!cleaned.contains("SECRETJITCONFIGVALUE") && !cleaned.contains("abcdefgh1234"));
}

#[test]
fn k10_7_a_line_is_cut_at_4096_bytes_on_a_character() {
    let cleaned = clean(&"é".repeat(5000), &[]);
    assert!(cleaned.len() <= 4096);
    assert!(cleaned.ends_with("é\n"));
}

#[test]
fn k10_7_the_log_goes_in_parts_from_the_end_that_the_hub_holds() {
    let mut log = Log::default();
    log.add("one\n");
    log.add("two\n");
    let part = log.part().expect("a part");
    assert_eq!(
        part,
        LogPart {
            from: 0,
            text: "one\ntwo\n".into()
        }
    );
    log.taken(Some(&part), Some(8));
    assert!(log.part().is_none());
    log.add("three\n");
    let part = log.part().expect("a part");
    assert_eq!(part.from, 8);
    // The hub holds a different end: the next part starts there, with the same text.
    log.taken(Some(&part), Some(5));
    assert_eq!(log.part().expect("again").from, 5);
}

#[test]
fn k10_7_a_part_is_at_most_64_kib_and_ends_on_a_line() {
    let mut log = Log::default();
    let line = format!("{}\n", "x".repeat(1000));
    for _ in 0..100 {
        log.add(&line);
    }
    let part = log.part().expect("a part");
    assert!(part.text.len() <= MAX_PART_BYTES);
    assert!(part.text.ends_with('\n'));
}
