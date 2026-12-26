#![expect(
    unsafe_code,
    reason = "the microphone, its permission and code signatures have narrow native C interfaces"
)]

use std::{
    ffi::{CString, c_char, c_int, c_void},
    os::fd::RawFd,
};

type Samples = extern "C" fn(*mut c_void, *const u8, u32);

unsafe extern "C" {
    fn anima_microphone_permission() -> i32;
    fn anima_microphone_ask() -> i32;
    fn anima_microphone_start(each: Samples, context: *mut c_void) -> *mut c_void;
    fn anima_microphone_stop(recording: *mut c_void);
    fn anima_own_team(out: *mut c_char, size: usize) -> i32;
    fn anima_peer_meets(socket: c_int, requirement: *const c_char) -> bool;
}

pub fn permission() -> i32 {
    // SAFETY: takes nothing and only reads the state of macOS.
    unsafe { anima_microphone_permission() }
}

pub fn ask() -> i32 {
    // SAFETY: takes nothing; it waits on this thread for the answer of the person.
    unsafe { anima_microphone_ask() }
}

/// The team of the signature of this process, empty for a signature with no team, `None` when it does not read.
pub fn own_team() -> Option<String> {
    let mut out = [0_u8; 64];
    // SAFETY: the C side writes at most `out.len()` bytes and gives the length without the last zero.
    let length = unsafe { anima_own_team(out.as_mut_ptr().cast(), out.len()) };
    let team = out.get(..usize::try_from(length).ok()?)?;
    team.iter()
        .all(u8::is_ascii_alphanumeric)
        .then(|| String::from_utf8_lossy(team).into_owned())
}

pub fn peer_meets(socket: RawFd, requirement: &str) -> bool {
    CString::new(requirement).is_ok_and(|text| {
        // SAFETY: the text lives through the call, and the C side only reads the socket's peer.
        unsafe { anima_peer_meets(socket, text.as_ptr()) }
    })
}

type Each = Box<dyn FnMut(&[u8]) + Send>;

/// An open microphone. Dropping it closes the microphone.
pub struct Open {
    recording: *mut c_void,
    each: *mut Each,
}

extern "C" fn pass(context: *mut c_void, bytes: *const u8, count: u32) {
    let Ok(count) = usize::try_from(count) else {
        return;
    };
    // SAFETY: `context` is the `Each` of an `Open`, which outlives the recording, and the audio queue makes one call at
    // a time. `bytes` holds `count` bytes for the time of this call.
    let (each, samples) = unsafe {
        (
            &mut *context.cast::<Each>(),
            std::slice::from_raw_parts(bytes, count),
        )
    };
    each(samples);
}

impl Open {
    /// `None` when macOS did not open the microphone.
    pub fn start(each: Each) -> Option<Self> {
        let each = Box::into_raw(Box::new(each));
        // SAFETY: `each` stays valid until `drop`, after the recording has stopped.
        let recording = unsafe { anima_microphone_start(pass, each.cast()) };
        if recording.is_null() {
            // SAFETY: no recording holds the pointer, which came from `Box::into_raw`.
            drop(unsafe { Box::from_raw(each) });
            return None;
        }
        Some(Self { recording, each })
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        // SAFETY: both pointers come from `start`; no call of `pass` follows the stop.
        unsafe {
            anima_microphone_stop(self.recording);
            drop(Box::from_raw(self.each));
        }
    }
}
