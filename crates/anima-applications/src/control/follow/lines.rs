use std::io::{self, Read};

use anima_applications_wire::{FollowFrame, MAX_OUTPUT_BYTES};
use zeroize::{Zeroize as _, Zeroizing};

const BLOCK: usize = 4 * 1024;
const MAX_FRAME: u32 = 8 * 1024 * 1024;

#[derive(Default)]
struct Line {
    bytes: Zeroizing<Vec<u8>>,
    cut: bool,
}

pub(super) fn copy(
    mut source: impl Read,
    tty: bool,
    mut send: impl FnMut(FollowFrame) -> io::Result<()>,
) -> io::Result<()> {
    let mut block = Zeroizing::new([0; BLOCK]);
    let mut streams = [Line::default(), Line::default()];
    if tty {
        loop {
            let count = source.read(block.as_mut())?;
            if count == 0 {
                return Ok(());
            }
            streams[0].read(&block[..count], &mut send)?;
        }
    }
    loop {
        let mut header = [0; 8];
        source.read_exact(&mut header)?;
        let channel = match header[..4] {
            [1, 0, 0, 0] => 0,
            [2, 0, 0, 0] => 1,
            _ => return Err(io::ErrorKind::InvalidData.into()),
        };
        let mut left = u32::from_be_bytes(header[4..].try_into().expect("frame length"));
        if left > MAX_FRAME {
            return Err(io::ErrorKind::InvalidData.into());
        }
        while left > 0 {
            let count = (left as usize).min(BLOCK);
            source.read_exact(&mut block[..count])?;
            streams[channel].read(&block[..count], &mut send)?;
            left -= u32::try_from(count).expect("a block is bounded");
        }
    }
}

impl Line {
    fn read(
        &mut self,
        input: &[u8],
        send: &mut impl FnMut(FollowFrame) -> io::Result<()>,
    ) -> io::Result<()> {
        for member in input.split_inclusive(|byte| *byte == b'\n') {
            let closed = member.ends_with(b"\n");
            let fragment = &member[..member.len() - usize::from(closed)];
            let keep = fragment.len().min(MAX_OUTPUT_BYTES - self.bytes.len());
            self.bytes.extend_from_slice(&fragment[..keep]);
            self.cut |= keep < fragment.len();
            if closed {
                let frame = normalized(&self.bytes, self.cut);
                self.bytes.as_mut_slice().zeroize();
                self.bytes.clear();
                self.cut = false;
                send(frame)?;
            }
        }
        Ok(())
    }
}

fn normalized(bytes: &[u8], cut: bool) -> FollowFrame {
    let mut text = String::new();
    let decoded = String::from_utf8_lossy(bytes);
    let mut chars = decoded.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' {
            skip_escape(&mut chars);
        } else if ch == '\t' || !ch.is_control() {
            if text.len() + ch.len_utf8() > MAX_OUTPUT_BYTES {
                return FollowFrame::Line { text, cut: true };
            }
            text.push(ch);
        }
    }
    FollowFrame::Line { text, cut }
}

fn skip_escape(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
    match chars.next() {
        Some('[') => {
            for ch in chars {
                if ('@'..='~').contains(&ch) {
                    break;
                }
            }
        }
        Some(']' | 'P' | '_' | '^') => {
            while let Some(ch) = chars.next() {
                if ch == '\u{0007}' || (ch == '\u{1b}' && chars.next_if_eq(&'\\').is_some()) {
                    break;
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn h92_log_bytes_stay_bounded_and_controls_are_removed() {
        let mut line = Line::default();
        let mut seen = Vec::new();
        line.read(b"\x1b[32mfirst\x1b[0m\r\n", &mut |frame| {
            let FollowFrame::Line { text, cut } = frame else {
                panic!("line")
            };
            seen.push((text, cut));
            Ok(())
        })
        .unwrap();
        let wide = [&vec![b'z'; MAX_OUTPUT_BYTES + 30][..], b"\n"].concat();
        line.read(&wide, &mut |frame| {
            let FollowFrame::Line { text, cut } = frame else {
                panic!("line")
            };
            seen.push((text, cut));
            Ok(())
        })
        .unwrap();
        assert_eq!(seen[0], ("first".to_owned(), false));
        assert_eq!(seen[1], ("z".repeat(MAX_OUTPUT_BYTES), true));
    }
}
