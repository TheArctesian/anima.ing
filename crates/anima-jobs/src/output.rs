//! The output of a job, cut into lines of at most 4096 bytes (K10 Section 7). A job may write a
//! line with no end; the rest of such a line is lost, and the program never holds more.

use daemon_core::work::socket::MAX_OUTPUT_LINE_BYTES;
use tokio::{
    io::{AsyncBufReadExt as _, AsyncRead, BufReader},
    sync::mpsc,
};

/// Sends each line of `reader` until its end, or until the receiver is gone.
pub async fn forward(reader: impl AsyncRead + Unpin, lines: mpsc::Sender<String>) {
    let mut reader = BufReader::new(reader);
    let mut line = Vec::new();
    let mut full = false;
    loop {
        let buffer = match reader.fill_buf().await {
            Ok(buffer) if !buffer.is_empty() => buffer,
            _ => break,
        };
        let end = buffer.iter().position(|byte| *byte == b'\n');
        let part = end.map_or(buffer, |at| &buffer[..at]);
        if !full {
            let room = MAX_OUTPUT_LINE_BYTES.saturating_sub(line.len());
            line.extend_from_slice(&part[..part.len().min(room)]);
        }
        let used = end.map_or(buffer.len(), |at| at + 1);
        reader.consume(used);
        let send = if end.is_some() {
            let send = !full;
            full = false;
            send
        } else if !full && line.len() >= MAX_OUTPUT_LINE_BYTES {
            full = true;
            true
        } else {
            false
        };
        if send && lines.send(text(&line)).await.is_err() {
            return;
        }
        if end.is_some() || send {
            line.clear();
        }
    }
    if !full && !line.is_empty() {
        let _ = lines.send(text(&line)).await;
    }
}

/// The text of a line with no control character, so that its message stays in the line limit of
/// the socket. The daemon cleans it again before the hub gets it.
fn text(line: &[u8]) -> String {
    String::from_utf8_lossy(line)
        .chars()
        .filter(|character| *character == '\t' || !character.is_control())
        .collect()
}
