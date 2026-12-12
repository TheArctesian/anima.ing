//! The frame of a call on the private socket of the tools of a tree (THR-127): the credential of
//! one thread, the length of the call in four bytes (big end first) and the call in JSON. The
//! reply is a length and JSON. A length is read, never trusted: it is checked against the most
//! bytes before any byte is kept, and a frame with bytes after its call is refused.

use serde_json::Value;

use super::tools::{BadCall, TreeCall};

/// The bytes of the credential of one thread.
pub const TOKEN_BYTES: usize = 32;
/// The most bytes of the JSON of one call.
pub const MOST_CALL_BYTES: usize = 64 * 1024;
/// The most bytes of the JSON of one reply.
pub const MOST_REPLY_BYTES: usize = 64 * 1024;

/// The credential of one thread.
pub type Token = [u8; TOKEN_BYTES];

/// Why a frame does not read.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FrameError {
    #[error("the frame is shorter than its head")]
    Short,
    #[error("the frame says it is longer than the most bytes of a call")]
    TooLong,
    #[error("the frame has more or fewer bytes than its length")]
    Length,
    #[error("the call is not JSON")]
    Json,
    #[error("{0}")]
    Call(#[from] BadCall),
}

/// The length that a head of four bytes gives, checked against `most`.
///
/// # Errors
/// [`FrameError::TooLong`] past `most`.
pub fn length(head: [u8; 4], most: usize) -> Result<usize, FrameError> {
    let length = usize::try_from(u32::from_be_bytes(head)).map_err(|_| FrameError::TooLong)?;
    if length > most {
        return Err(FrameError::TooLong);
    }
    Ok(length)
}

/// The frame of `call` with the credential `token`.
#[must_use]
pub fn call_frame(token: &Token, call: &TreeCall) -> Option<Vec<u8>> {
    let json = serde_json::to_vec(&call.wire()).ok()?;
    let head = u32::try_from(json.len())
        .ok()
        .filter(|_| json.len() <= MOST_CALL_BYTES)?;
    let mut frame = Vec::with_capacity(TOKEN_BYTES + 4 + json.len());
    frame.extend_from_slice(token);
    frame.extend_from_slice(&head.to_be_bytes());
    frame.extend_from_slice(&json);
    Some(frame)
}

/// The credential and the call of one whole frame.
///
/// # Errors
/// [`FrameError`] for a short frame, a length past the most or not equal to the rest, JSON that
/// does not read, or a call that does not fit.
pub fn read_call(frame: &[u8]) -> Result<(Token, TreeCall), FrameError> {
    if frame.len() < TOKEN_BYTES + 4 {
        return Err(FrameError::Short);
    }
    let (token, rest) = frame.split_at(TOKEN_BYTES);
    let (head, body) = rest.split_at(4);
    let head: [u8; 4] = head.try_into().map_err(|_| FrameError::Short)?;
    if length(head, MOST_CALL_BYTES)? != body.len() {
        return Err(FrameError::Length);
    }
    let value: Value = serde_json::from_slice(body).map_err(|_| FrameError::Json)?;
    let token: Token = token.try_into().map_err(|_| FrameError::Short)?;
    Ok((token, TreeCall::from_wire(&value)?))
}

#[cfg(test)]
mod tests {
    use super::{FrameError, MOST_CALL_BYTES, TOKEN_BYTES, call_frame, read_call};
    use crate::tree::{LetterKind, TreeCall};
    use proptest::prelude::*;
    use uuid::Uuid;

    #[test]
    fn thr_127_a_frame_reads_back_and_a_lying_length_is_refused() {
        let call = TreeCall::Send {
            to: Uuid::max(),
            kind: LetterKind::Question,
            text: "why?".into(),
        };
        let frame = call_frame(&[9; TOKEN_BYTES], &call).expect("a frame");
        assert_eq!(read_call(&frame), Ok(([9; TOKEN_BYTES], call)));
        let mut longer = frame.clone();
        longer.push(b' ');
        assert_eq!(read_call(&longer), Err(FrameError::Length));
        let mut huge = frame[..TOKEN_BYTES].to_vec();
        huge.extend_from_slice(&u32::MAX.to_be_bytes());
        assert_eq!(read_call(&huge), Err(FrameError::TooLong));
        assert_eq!(read_call(&frame[..10]), Err(FrameError::Short));
    }

    #[test]
    fn thr_127_a_call_past_the_most_bytes_makes_no_frame() {
        let call = TreeCall::Send {
            to: Uuid::nil(),
            kind: LetterKind::Message,
            text: "a".repeat(MOST_CALL_BYTES),
        };
        assert_eq!(call_frame(&[0; TOKEN_BYTES], &call), None);
    }

    proptest! {
        #[test]
        fn thr_127_any_bytes_read_as_a_call_or_an_error_and_never_panic(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
            let _ = read_call(&bytes);
        }

        #[test]
        fn thr_127_a_frame_with_a_changed_length_never_reads(text in ".{1,200}", delta in 1u32..1000) {
            let call = TreeCall::Send { to: Uuid::nil(), kind: LetterKind::Message, text };
            let mut frame = call_frame(&[1; TOKEN_BYTES], &call).expect("a frame");
            let head: [u8; 4] = frame[TOKEN_BYTES..TOKEN_BYTES + 4].try_into().expect("four");
            let changed = u32::from_be_bytes(head).wrapping_add(delta);
            frame[TOKEN_BYTES..TOKEN_BYTES + 4].copy_from_slice(&changed.to_be_bytes());
            prop_assert!(read_call(&frame).is_err());
        }
    }
}
