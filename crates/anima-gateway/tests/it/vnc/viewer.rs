use anima_gateway::vnc::viewer::{NotAllowed, Permitted, Viewer};
use proptest::prelude::*;

const ALL: Permitted = Permitted {
    input: true,
    paste: true,
};
const KEY_DOWN: [u8; 8] = [4, 1, 0, 0, 0, 0, 0, 0x61];
const KEY_UP: [u8; 8] = [4, 0, 0, 0, 0, 0, 0, 0x61];
const DRAG: [u8; 6] = [5, 1, 0, 10, 0, 20];

fn encodings(count: u16) -> Vec<u8> {
    let mut message = vec![2, 0];
    message.extend(count.to_be_bytes());
    message.extend(vec![0; usize::from(count) * 4]);
    message
}

/// Scroll or gesture (23) and the viewer's description (33).
fn apple(kind: u8, body: u16) -> Vec<u8> {
    let mut message = vec![kind, 0];
    message.extend(body.to_be_bytes());
    message.extend(vec![7; usize::from(body)]);
    message
}

fn cut_text(text: &[u8]) -> Vec<u8> {
    let mut message = vec![6, 0, 0, 0];
    message.extend(u32::try_from(text.len()).expect("short").to_be_bytes());
    message.extend(text);
    message
}

fn apple_clipboard(packed: &[u8]) -> Vec<u8> {
    let mut message = vec![31, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0];
    message.extend(u32::try_from(packed.len()).expect("short").to_be_bytes());
    message.extend(packed);
    message
}

fn picture() -> Vec<u8> {
    let mut format = vec![0; 20];
    format[4] = 32;
    let mut messages = [format, encodings(9), apple(33, 62)].concat();
    messages.extend([3, 0, 0, 0, 0, 0, 0, 9, 0, 9]);
    messages.extend([9, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, 0, 9]);
    messages.extend([13, 0, 0, 0, 0, 0, 0, 1]);
    messages.extend([11, 0, 0, 0, 0, 0, 0, 1]);
    messages.extend([21, 0, 0, 1, 0, 0, 0, 0]);
    messages
}

fn input() -> Vec<u8> {
    [&KEY_DOWN[..], &KEY_UP, &DRAG, &apple(23, 54)].concat()
}

fn paste() -> Vec<u8> {
    [cut_text(b"a secret"), apple_clipboard(&[4; 300])].concat()
}

/// In pieces of `size` bytes, as a network may cut the stream.
fn received(viewer: &mut Viewer, bytes: &[u8], size: usize) -> Result<Vec<u8>, NotAllowed> {
    let mut passed = Vec::new();
    for piece in bytes.chunks(size) {
        passed.extend(viewer.receive(piece)?);
    }
    Ok(passed)
}

proptest! {
    #[test]
    fn each_permitted_message_passes_unchanged_however_the_stream_is_cut(size in 1_usize..400) {
        let all = [picture(), input(), paste(), picture()].concat();
        prop_assert_eq!(received(&mut Viewer::new(ALL), &all, size), Ok(all));
    }

    #[test]
    fn a_view_only_session_passes_no_input_and_no_paste(size in 1_usize..400) {
        let mut viewer = Viewer::new(Permitted { input: false, paste: false });
        let sent = [picture(), input(), paste(), picture()].concat();
        prop_assert_eq!(received(&mut viewer, &sent, size), Ok([picture(), picture()].concat()));
        prop_assert!(viewer.release().is_empty());
    }

    #[test]
    fn no_bytes_make_it_panic(bytes in proptest::collection::vec(any::<u8>(), 0..600)) {
        let _ = Viewer::new(ALL).receive(&bytes);
    }
}

#[test]
fn a_device_that_takes_no_paste_still_gets_the_keys() {
    let mut viewer = Viewer::new(Permitted {
        input: true,
        paste: false,
    });
    let sent = [paste(), input()].concat();
    assert_eq!(viewer.receive(&sent), Ok(input()));
}

#[test]
fn messages_that_a_viewer_may_not_send_end_the_session() {
    // High Performance mode, virtual displays, a new screen size, a key as its scan code, input
    // the gateway cannot read, and the answer to Apple's choice of session.
    for refused in [
        vec![18],
        vec![29],
        vec![251],
        vec![255],
        vec![16],
        vec![0, 0x48],
    ] {
        assert_eq!(
            Viewer::new(ALL).receive(&refused),
            Err(NotAllowed::MessageType)
        );
    }
}

#[test]
fn a_message_that_says_it_is_very_long_ends_the_session() {
    for long in [
        vec![2, 0, 0xff, 0xff],
        vec![6, 0, 0, 0, 0xff, 0xff, 0xff, 0xff],
        vec![31, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0, 0, 0],
        vec![23, 0, 0xff, 0xff],
    ] {
        assert_eq!(Viewer::new(ALL).receive(&long), Err(NotAllowed::TooLong));
    }
}

#[test]
fn what_is_held_is_released_once() {
    let mut viewer = Viewer::new(ALL);
    let shift = [4, 1, 0, 0, 0, 0, 0xff, 0xe1];
    let sent = [&KEY_DOWN[..], &shift, &KEY_UP, &DRAG].concat();
    viewer.receive(&sent).expect("input");
    let released = [&[5, 0, 0, 10, 0, 20][..], &[4, 0, 0, 0, 0, 0, 0xff, 0xe1]].concat();
    assert_eq!(viewer.release(), released);
    assert_eq!(viewer.release(), Vec::<u8>::new());
}

#[test]
fn ra_061_a_key_past_the_bound_does_not_reach_the_device() {
    let mut viewer = Viewer::new(ALL);
    let keys: Vec<u8> = (0..100)
        .flat_map(|key| [4, 1, 0, 0, 0, 0, 0, key])
        .collect();
    let passed = viewer.receive(&keys).expect("input");
    assert_eq!(passed, keys[..64 * 8]);
    assert_eq!(viewer.release().len(), passed.len());
}
