//! The key to hold, and Esc while a request runs. macOS gives keys to the main thread only, so they live there.

use std::cell::RefCell;

use anima_hold_key::{Held, HoldError, Key, Press, hold};
use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_log::log;

use super::{Voice, held, saved::TalkKey, turn};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyProblem {
    Taken,
    Accessibility,
}

thread_local! {
    static TALK: RefCell<Option<Held>> = const { RefCell::new(None) };
    static ESCAPE: RefCell<Option<Held>> = const { RefCell::new(None) };
}

fn key(of: TalkKey) -> Key {
    match of {
        TalkKey::OptionSpace => Key::OptionSpace,
        TalkKey::RightCommand => Key::RightCommand,
        TalkKey::F5 => Key::F5,
    }
}

fn on_main(app: &AppHandle, work: impl FnOnce() + Send + 'static) {
    if app.run_on_main_thread(work).is_err() {
        log::warn!("a key of voice control did not change: the app is closing");
    }
}

/// Gives the old key back and takes the chosen one, or none when voice is off.
pub fn renew(app: &AppHandle, voice: &Voice) {
    let (app, voice) = (app.clone(), voice.clone());
    on_main(&app.clone(), move || take(&app, &voice));
}

/// The same, and waits until the key is taken, so that the caller can say what went wrong. Never call it on the main thread.
pub fn renew_and_wait(app: &AppHandle, voice: &Voice) {
    let (done, wait) = std::sync::mpsc::channel();
    let (handle, shared) = (app.clone(), voice.clone());
    on_main(app, move || {
        take(&handle, &shared);
        let _ = done.send(());
    });
    // An error means that the app is closing, and `on_main` said so.
    let _ = wait.recv();
}

fn take(app: &AppHandle, voice: &Voice) {
    TALK.take();
    let choice = voice.choice();
    let mut problem = None;
    if choice.talk {
        let (handle, shared) = (app.clone(), voice.clone());
        let told = move |press| match press {
            Press::Down => turn::begin(&handle, &shared),
            Press::Up => turn::finish(&handle, &shared),
            Press::Abandoned => turn::abandon(&handle, &shared),
        };
        match hold(key(choice.key), told) {
            Ok(held) => TALK.set(Some(held)),
            Err(HoldError::Taken) => problem = Some(KeyProblem::Taken),
            Err(HoldError::NotAllowed) => problem = Some(KeyProblem::Accessibility),
        }
    }
    *held(&voice.0.key_problem) = problem;
}

/// Esc stops the request. Outside a request the other applications keep it.
pub fn take_escape(app: &AppHandle, voice: &Voice) {
    let (app, voice) = (app.clone(), voice.clone());
    on_main(&app.clone(), move || {
        let told = move |press| {
            if press == Press::Down {
                turn::cancel(&app, &voice);
            }
        };
        // With Esc in use elsewhere, the button of the bar still stops the request.
        ESCAPE.set(hold(Key::Escape, told).ok());
    });
}

pub fn give_escape_back(app: &AppHandle) {
    on_main(app, || drop(ESCAPE.take()));
}
