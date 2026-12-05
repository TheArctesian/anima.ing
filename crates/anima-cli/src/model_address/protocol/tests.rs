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
            output: Some(2)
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
