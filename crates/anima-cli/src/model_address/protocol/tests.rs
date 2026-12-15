use super::*;

#[test]
fn chat_stream_forwards_complete_lines_and_does_not_leak_runtime_copy_or_hidden_usage() {
    let mut lines = EventLines::new("operator-alias".into(), true);
    let mut chunk = Bytes::from_static(b"data: {\"model\":\"private-copy\",\"choices\":[");
    assert!(lines.next(&mut chunk).unwrap().is_none());
    assert!(chunk.is_empty());
    let mut chunk = Bytes::from_static(b"{\"delta\":{\"content\":\"Hi\"}}]}\n\ndata: {\"usage\":{\"prompt_tokens\":4,\"completion_tokens\":2},\"choices\":[]}\n\ndata: [DONE]\n\n");
    let mut forwarded = Vec::new();
    while !chunk.is_empty() {
        if let Some(line) = lines.next(&mut chunk).unwrap() {
            forwarded.extend_from_slice(&line);
        }
    }
    let wire = String::from_utf8(forwarded).unwrap();
    assert!(wire.contains("operator-alias"));
    assert!(wire.contains("Hi"));
    assert!(wire.contains("data: [DONE]"));
    assert!(!wire.contains("private-copy"));
    assert!(!wire.contains("prompt_tokens"));
    assert_eq!(
        lines.finish().unwrap(),
        Usage {
            input: Some(4),
            output: Some(2),
            timing: None
        }
    );
}

#[test]
fn runtime_stream_rejects_oversized_lines_and_truncated_final_frames() {
    let mut lines = EventLines::new("model".into(), false);
    assert!(matches!(
        lines.next(&mut Bytes::from(vec![b'x'; MAX_EVENT_LINE + 1])),
        Err(RuntimeReplyError::TooLarge)
    ));
    lines.next(&mut Bytes::from_static(b"data: {")).unwrap();
    assert!(matches!(lines.finish(), Err(RuntimeReplyError::Truncated)));
}

#[test]
fn decode_clock_accepts_matching_final_counts_and_ignores_unrelated_timings() {
    let mut usage = Usage::default();
    usage.update(&json!({"timings":{"predicted_n":32,"predicted_ms":512.9}}));
    assert_eq!(usage.decode_ms(), None);
    usage.update(&json!({"usage":{"completion_tokens":32}}));
    assert_eq!(usage.decode_ms(), Some(513));
    usage.update(&json!({"usage":{"completion_tokens":128}}));
    assert_eq!(usage.decode_ms(), None);
    for ms in [-3.0, 0.0, 1.0e20] {
        let mut bad = Usage::default();
        bad.update(&json!({"usage":{"completion_tokens":16},"timings":{"predicted_n":16,"predicted_ms":ms}}));
        assert_eq!(bad.decode_ms(), None);
    }
}
