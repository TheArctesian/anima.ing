//! One request: the person holds the key and speaks, lets go, and sees the words.

use std::sync::{
    Mutex,
    atomic::{AtomicU64, Ordering},
};

use anima_cli::model_address::{HearError, NotReady, hear, speech_folder, speech_ready};
use tauri::{AppHandle, async_runtime::JoinHandle};
use tauri_plugin_log::log;
use zeroize::Zeroizing;

use super::{
    Voice,
    bar::{self, Line},
    error::VoiceError,
    held, keys,
    microphone::Microphone,
    models,
};

/// A quarter of a second: 16,000 samples of two bytes each second. A shorter press is a slip.
const SHORTEST: usize = 8_000;

/// Each request has a number. An answer for an older number is thrown away.
#[derive(Default)]
pub struct Turn {
    number: AtomicU64,
    /// The request that has the microphone open; zero when none has.
    recording: AtomicU64,
    /// The last request whose key went up. It must not open the microphone after that.
    released: AtomicU64,
    hearing: Mutex<Option<JoinHandle<()>>>,
}

impl Turn {
    /// Ends the request before this one. Dropping its call closes the connection, and the model stops its work.
    fn next(&self) -> u64 {
        if let Some(before) = held(&self.hearing).take() {
            before.abort();
        }
        self.number.fetch_add(1, Ordering::AcqRel) + 1
    }

    fn is(&self, number: u64) -> bool {
        self.number.load(Ordering::Acquire) == number
    }
}

pub(super) fn no_words(problem: &HearError) -> &'static str {
    match problem {
        HearError::NotReady(NotReady::Off) => {
            "The speech model is off. Turn voice on again in Settings."
        }
        HearError::NotReady(NotReady::Loading) => {
            "The speech model is still loading. Try again in a moment."
        }
        HearError::NotReady(NotReady::Stopped(reason)) => stopped(reason),
        HearError::NotReady(NotReady::NoAnswer) => "The daemon of this Mac does not answer.",
        HearError::Empty => "No sound came from the microphone.",
        HearError::TooLong => "That was too long for the speech model.",
        HearError::NoAnswer => "The speech model did not answer.",
        HearError::Failed => "The speech model could not read that.",
    }
}

fn stopped(reason: &str) -> &'static str {
    match reason {
        "memory_busy" | "memory_share" => "There is not enough free memory for the speech model.",
        "quiet_hours" => "The speech model is off in the quiet hours of this Mac.",
        "maintenance" => "The speech model is off during maintenance.",
        "switch_off" | "off_in_hub" => "Models are off on this Mac.",
        "copy_missing" => "The speech model is not on this Mac.",
        "copy_changed" => "The files of the speech model changed. Turn voice on again in Settings.",
        "runtime_missing" => "The program that runs the speech model is not installed.",
        "probe_failed" | "stopped_by_hub" => {
            "The speech model stopped. Turn voice on again in Settings."
        }
        _ => "The speech model stopped.",
    }
}

/// The daemon waits before it tries again by itself, up to 4 hours. For each other reason a new try changes nothing.
pub(super) fn waits_to_try(problem: &NotReady) -> bool {
    matches!(problem, NotReady::Stopped(reason) if matches!(reason.as_str(), "load_failed" | "memory_busy"))
}

fn problem(error: VoiceError) -> &'static str {
    match error {
        VoiceError::MicrophoneOff => "The microphone is off for Anima. Allow it in Settings.",
        VoiceError::NoMicrophone => "The microphone did not open.",
        VoiceError::NoMicrophoneProgram => "This build of Anima cannot use the microphone.",
        _ => "The microphone program did not answer.",
    }
}

/// The key went down. The work goes to a thread of its own, because macOS waits for the main thread.
pub fn begin(app: &AppHandle, voice: &Voice) {
    let number = voice.0.turn.next();
    let (app, voice) = (app.clone(), voice.clone());
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(Err(not_ready)) = speech_folder().map(|folder| speech_ready(&folder)) {
            let again = waits_to_try(&not_ready);
            fail(&app, &voice, number, no_words(&not_ready.into()));
            if again && models::ask_again().is_ok() {
                let text = "The speech model stopped. Anima is starting it again.";
                fail(&app, &voice, number, text);
            }
            return;
        }
        let mut microphone = held(&voice.0.microphone);
        let turn = &voice.0.turn;
        // The person let go or stopped while the lock was busy.
        if !turn.is(number) || turn.released.load(Ordering::Acquire) == number {
            return;
        }
        // A request that stopped a moment ago can still have it open.
        if turn.recording.swap(0, Ordering::AcqRel) != 0
            && let Some(Err(_)) = microphone.as_mut().map(Microphone::finish)
        {
            microphone.take();
        }
        match record(&mut microphone) {
            Ok(()) => {
                turn.recording.store(number, Ordering::Release);
                // Stopped while the microphone opened: the stop closes it as soon as this lock is free.
                if !turn.is(number) {
                    return;
                }
                bar::show(&app, &voice, &Line::live());
                keys::take_escape(&app, &voice);
            }
            Err(error) => {
                microphone.take();
                drop(microphone);
                log::warn!("the microphone did not open: {}", error.code());
                fail(&app, &voice, number, problem(error));
            }
        }
    });
}

/// The program can have ended since the last request, so a second try starts it again.
fn record(slot: &mut Option<Microphone>) -> Result<(), VoiceError> {
    if let Some(running) = slot.as_mut()
        && running.record().is_ok()
    {
        return Ok(());
    }
    *slot = None;
    slot.insert(Microphone::start()?).record()
}

/// Closes the microphone when this request opened it.
fn close(voice: &Voice, number: u64) -> Option<Result<Zeroizing<Vec<u8>>, VoiceError>> {
    let mut microphone = held(&voice.0.microphone);
    voice.0.turn.released.store(number, Ordering::Release);
    let opened = voice
        .0
        .turn
        .recording
        .compare_exchange(number, 0, Ordering::AcqRel, Ordering::Acquire)
        .is_ok();
    let heard = microphone.as_mut().filter(|_| opened)?.finish();
    if heard.is_err() {
        microphone.take();
    }
    Some(heard)
}

fn fail(app: &AppHandle, voice: &Voice, number: u64, text: &'static str) {
    if voice.0.turn.is(number) {
        keys::give_escape_back(app);
        bar::show(app, voice, &Line::bad(text));
    }
}

/// The key went up: the words go to the speech model of this Mac.
pub fn finish(app: &AppHandle, voice: &Voice) {
    let number = voice.0.turn.number.load(Ordering::Acquire);
    let (handle, shared) = (app.clone(), voice.clone());
    let work = tauri::async_runtime::spawn(async move {
        let closing = shared.clone();
        let closed = tauri::async_runtime::spawn_blocking(move || close(&closing, number)).await;
        let heard = match closed {
            Ok(Some(Ok(heard))) => heard,
            Ok(Some(Err(error))) => return fail(&handle, &shared, number, problem(error)),
            // The request ended before the microphone opened, and the bar already says why.
            Ok(None) | Err(_) => return,
        };
        if heard.len() < SHORTEST {
            return fail(&handle, &shared, number, "Hold the key while you speak.");
        }
        bar::show(&handle, &shared, &Line::work());
        let answer = match speech_folder() {
            Some(folder) => hear(&folder, heard).await,
            None => Err(NotReady::NoAnswer.into()),
        };
        match answer {
            Err(error) => fail(&handle, &shared, number, no_words(&error)),
            Ok(words) if words.trim().is_empty() => {
                fail(&handle, &shared, number, "I heard no words.");
            }
            Ok(words) if shared.0.turn.is(number) => {
                keys::give_escape_back(&handle);
                bar::show(&handle, &shared, &Line::heard(words.trim()));
            }
            Ok(_) => {}
        }
    });
    *held(&voice.0.turn.hearing) = Some(work);
}

fn end(app: &AppHandle, voice: &Voice) {
    let number = voice.0.turn.number.load(Ordering::Acquire);
    voice.0.turn.next();
    keys::give_escape_back(app);
    let voice = voice.clone();
    // What it heard is wiped with the answer.
    tauri::async_runtime::spawn_blocking(move || drop(close(&voice, number)));
}

/// Esc or Stop.
pub fn cancel(app: &AppHandle, voice: &Voice) {
    end(app, voice);
    bar::show(app, voice, &Line::bad("Stopped. Nothing was pressed."));
}

/// The key was a part of a shortcut of a different application.
pub fn abandon(app: &AppHandle, voice: &Voice) {
    end(app, voice);
    bar::hide(app, voice);
}
