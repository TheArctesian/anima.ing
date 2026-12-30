//! JSON text with a limit of its size inside a different JSON text. Pure.

use std::io;

/// JSON text that goes into a string of a different JSON text. It stops at the first byte that
/// makes that string too long, so a large workstream is not encoded in full to be thrown away.
pub(super) struct Fitted {
    pub(super) written: Vec<u8>,
    left: usize,
}

impl Fitted {
    /// The two quotes of the string count too.
    pub(super) const fn new(most: usize) -> Self {
        Self {
            written: Vec::new(),
            left: most - 2,
        }
    }
}

impl io::Write for Fitted {
    /// The writer of JSON gives no control character, so only a quote and a backslash grow.
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let grown = bytes.iter().filter(|byte| matches!(byte, b'"' | b'\\'));
        let left = self.left.checked_sub(bytes.len() + grown.count());
        self.left = left.ok_or(io::ErrorKind::FileTooLarge)?;
        self.written.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
