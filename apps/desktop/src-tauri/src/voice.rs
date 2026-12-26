//! "Talk from this Mac" (VOC-001 to VOC-005): the key that the person holds, the words that the speech model of this Mac
//! hears, and the bar that shows them. Only the main web view may ask (WEB-007). No words and no audio reach a file, a
//! log or the hub (VOC-005, LOG-007).

mod bar;
pub mod commands;
mod error;
mod keys;
mod microphone;
mod models;
mod place;
mod saved;
mod turn;

use std::{
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use tauri::{AppHandle, Manager as _};
use tauri_plugin_log::log;

use microphone::Microphone;
use saved::Choice;

/// What the key, the bar and the settings share.
#[derive(Clone)]
pub struct Voice(Arc<Inner>);

struct Inner {
    folder: PathBuf,
    choice: Mutex<Choice>,
    /// Why the key does not work now.
    key_problem: Mutex<Option<keys::KeyProblem>>,
    microphone: Mutex<Option<Microphone>>,
    turn: turn::Turn,
    bar: bar::Shown,
}

fn held<T>(part: &Mutex<T>) -> MutexGuard<'_, T> {
    // A panic in one change must not end voice control: the state inside is still whole.
    part.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Voice {
    fn choice(&self) -> Choice {
        *held(&self.0.choice)
    }
}

/// Takes the key again when the person turned voice on before.
pub fn start(app: &AppHandle) {
    let Ok(folder) = app.path().app_config_dir() else {
        log::warn!("voice control is off: the app has no configuration folder");
        return;
    };
    let voice = Voice(Arc::new(Inner {
        choice: Mutex::new(saved::load(&folder)),
        folder,
        key_problem: Mutex::default(),
        microphone: Mutex::default(),
        turn: turn::Turn::default(),
        bar: bar::Shown::default(),
    }));
    app.manage(voice.clone());
    // The setup of the application runs on the main thread, which the keys need.
    keys::renew(app, &voice);
}

/// Whether the key must go on working after the person closes the main window.
pub fn listens(app: &AppHandle) -> bool {
    app.try_state::<Voice>()
        .is_some_and(|voice| voice.choice().talk)
}

/// Closes the microphone and ends its program.
pub fn stop(app: &AppHandle) {
    if let Some(voice) = app.try_state::<Voice>() {
        held(&voice.0.microphone).take();
    }
}

#[cfg(test)]
mod tests;
