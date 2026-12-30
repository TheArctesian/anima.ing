//! One request of the console: one line of at most `REQUEST_BYTES`.
use std::io;
use tokio::io::{AsyncBufRead, AsyncBufReadExt as _, AsyncReadExt as _};
use zeroize::Zeroizing;

/// The most bytes of one request, with its line end. The unlock reply publishes it, and
/// `os/console/operations.py` has it for a session that does not.
pub const REQUEST_BYTES: usize = 65_536;

pub enum Frame {
    Request(Zeroizing<Vec<u8>>),
    TooLong,
    /// The console closed the input. A line without its end was not sent whole, so it is no request.
    End,
}

/// The next line. One that is too long is read to its end and forgotten, so the next one is good.
pub async fn next(input: &mut (impl AsyncBufRead + Unpin)) -> io::Result<Frame> {
    let mut line = Zeroizing::new(Vec::with_capacity(REQUEST_BYTES));
    let most = u64::try_from(REQUEST_BYTES).map_err(io::Error::other)?;
    let read = (&mut *input)
        .take(most)
        .read_until(b'\n', &mut line)
        .await?;
    if line.last() == Some(&b'\n') {
        return Ok(Frame::Request(line));
    }
    if read < REQUEST_BYTES {
        return Ok(Frame::End);
    }
    forget_line(input).await?;
    Ok(Frame::TooLong)
}

/// Holds no more of the line than the buffer of `input`.
async fn forget_line(input: &mut (impl AsyncBufRead + Unpin)) -> io::Result<()> {
    loop {
        let buffer = input.fill_buf().await?;
        let end = buffer.iter().position(|byte| *byte == b'\n');
        let used = end.map_or(buffer.len(), |end| end + 1);
        let ended = end.is_some() || buffer.is_empty();
        input.consume(used);
        if ended {
            return Ok(());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(bytes: usize) -> Vec<u8> {
        let mut line = vec![b'a'; bytes - 1];
        line.push(b'\n');
        line
    }

    /// The length of each request, or `None` for a line that was too long.
    async fn read(input: &[u8]) -> Vec<Option<usize>> {
        // A small buffer, so that a long line comes in many parts.
        let mut input = tokio::io::BufReader::with_capacity(1_000, input);
        let mut lines = Vec::new();
        loop {
            match next(&mut input).await.expect("read") {
                Frame::Request(line) => lines.push(Some(line.len())),
                Frame::TooLong => lines.push(None),
                Frame::End => return lines,
            }
        }
    }

    #[tokio::test]
    async fn a_line_over_the_limit_is_forgotten_and_the_next_one_is_read() {
        let sizes = [REQUEST_BYTES, REQUEST_BYTES + 1, 3, REQUEST_BYTES * 5, 4];
        let input = sizes.map(line).concat();
        let lines = [Some(REQUEST_BYTES), None, Some(3), None, Some(4)];
        assert_eq!(read(&input).await, lines);
    }

    #[tokio::test]
    async fn a_line_without_its_end_is_no_request() {
        assert_eq!(read(b"{}").await, []);
        assert_eq!(read(b"{}\n{\"id\"").await, [Some(3)]);
        assert_eq!(read(&vec![b'a'; REQUEST_BYTES * 2]).await, [None]);
    }

    #[test]
    fn the_console_has_the_same_limit() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../os/console/operations.py");
        let Ok(text) = std::fs::read_to_string(&path) else {
            // The Nix build of the session copies only the crates, not the console.
            assert!(!path.parent().is_some_and(std::path::Path::exists));
            return;
        };
        let own = format!("\nREQUEST_BYTES = {REQUEST_BYTES}\n");
        assert!(text.contains(&own), "{own}");
    }
}
