//! What the setup and the settings of the main window read and change.

use anima_microphone::message::Permission;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State, Webview};
use tauri_plugin_log::log;
use uuid::Uuid;

use super::{
    Voice,
    error::VoiceError,
    held,
    keys::{self, KeyProblem},
    microphone::Microphone,
    models::{self, Models},
    saved::{self, Choice, TalkKey},
};
use crate::os_program;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum MicrophoneState {
    NotAsked,
    Restricted,
    Denied,
    Allowed,
    /// This build does not carry the program, or it did not start.
    Unavailable,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    talk: bool,
    key: TalkKey,
    key_problem: Option<KeyProblem>,
    microphone: MicrophoneState,
    accessibility: bool,
    models: Option<Models>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pane {
    Microphone,
    Accessibility,
}

impl Pane {
    const fn address(self) -> &'static str {
        match self {
            Self::Microphone => {
                "x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Privacy_Microphone"
            }
            Self::Accessibility => {
                "x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Privacy_Accessibility"
            }
        }
    }
}

fn permission(
    voice: &Voice,
    read: fn(&mut Microphone) -> Result<Permission, VoiceError>,
) -> Result<Permission, VoiceError> {
    let mut slot = held(&voice.0.microphone);
    if let Some(running) = slot.as_mut()
        && let Ok(permission) = running.permission()
        && permission != Permission::NotAsked
    {
        return Ok(permission);
    }
    slot.take();
    let answer = read(slot.insert(Microphone::start()?));
    if answer.is_err() || !voice.choice().talk {
        // With voice off, no program of the microphone stays.
        slot.take();
    }
    answer
}

fn status(voice: &Voice, microphone: Result<Permission, VoiceError>) -> Status {
    let choice = voice.choice();
    Status {
        talk: choice.talk,
        key: choice.key,
        key_problem: *held(&voice.0.key_problem),
        microphone: match microphone {
            Ok(Permission::NotAsked) => MicrophoneState::NotAsked,
            Ok(Permission::Restricted) => MicrophoneState::Restricted,
            Ok(Permission::Denied) => MicrophoneState::Denied,
            Ok(Permission::Allowed) => MicrophoneState::Allowed,
            Err(_) => MicrophoneState::Unavailable,
        },
        accessibility: anima_hold_key::accessibility_allowed(),
        models: models::read(),
    }
}

async fn change<T: Send + 'static>(
    webview: &Webview,
    voice: &State<'_, Voice>,
    work: impl FnOnce(&Voice) -> Result<T, VoiceError> + Send + 'static,
) -> Result<T, VoiceError> {
    crate::web_view::caller(webview.label()).map_err(|_| VoiceError::Caller)?;
    let voice = voice.inner().clone();
    let done = tauri::async_runtime::spawn_blocking(move || work(&voice))
        .await
        .unwrap_or(Err(VoiceError::Models));
    if let Err(error) = &done {
        log::warn!("a voice change failed: {}", error.code());
    }
    done
}

/// macOS shows nothing for it.
#[tauri::command]
pub async fn voice_read(webview: Webview, voice: State<'_, Voice>) -> Result<Status, VoiceError> {
    change(&webview, &voice, |voice| {
        Ok(status(voice, permission(voice, Microphone::permission)))
    })
    .await
}

/// macOS asks the person for the microphone, one time only.
#[tauri::command]
pub async fn voice_microphone_ask(
    webview: Webview,
    voice: State<'_, Voice>,
) -> Result<Status, VoiceError> {
    change(&webview, &voice, |voice| {
        let answer = permission(voice, Microphone::ask)?;
        Ok(status(voice, Ok(answer)))
    })
    .await
}

/// The daemon keeps the speech model loaded from now on. The model that picks the action stays as it is.
#[tauri::command]
pub async fn voice_speech_on(
    webview: Webview,
    voice: State<'_, Voice>,
    copy: Uuid,
) -> Result<Status, VoiceError> {
    change(&webview, &voice, move |voice| {
        let before = models::read().ok_or(VoiceError::Daemon)?;
        models::turn_on(copy, before.choice.copy)?;
        Ok(status(voice, permission(voice, Microphone::permission)))
    })
    .await
}

/// Keeps the choice and takes or gives back the key. Off closes the microphone.
fn choose(app: &AppHandle, voice: &Voice, choice: Choice) -> Result<(), VoiceError> {
    let was = voice.choice();
    saved::save(&voice.0.folder, choice).map_err(|_| VoiceError::Save)?;
    *held(&voice.0.choice) = choice;
    keys::renew_and_wait(app, voice);
    if was.talk && !choice.talk {
        held(&voice.0.microphone).take();
        models::turn_off()?;
    }
    Ok(())
}

/// "Talk from this Mac": the switch and the key. Off also lets the daemon unload the models.
#[tauri::command]
pub async fn voice_talk(
    app: AppHandle,
    webview: Webview,
    voice: State<'_, Voice>,
    choice: Choice,
) -> Result<Status, VoiceError> {
    change(&webview, &voice, move |voice| {
        choose(&app, voice, choice)?;
        Ok(status(voice, permission(voice, Microphone::permission)))
    })
    .await
}

/// The extension Voice control is off on the hub (EXT-025). The chosen key stays for the next time, and a Mac that does
/// not listen starts no program for this.
#[tauri::command]
pub async fn voice_off(
    app: AppHandle,
    webview: Webview,
    voice: State<'_, Voice>,
) -> Result<(), VoiceError> {
    change(&webview, &voice, move |voice| {
        match voice.choice().silenced() {
            Some(choice) => choose(&app, voice, choice),
            None => Ok(()),
        }
    })
    .await
}

/// The web view names one of two panes, never an address.
#[tauri::command]
pub async fn voice_settings_open(webview: Webview, pane: Pane) -> Result<(), VoiceError> {
    crate::web_view::caller(webview.label()).map_err(|_| VoiceError::Caller)?;
    tauri::async_runtime::spawn_blocking(move || {
        os_program::open("/usr/bin/open", pane.address().as_ref())
    })
    .await
    .ok()
    .and_then(Result::ok)
    .ok_or(VoiceError::Settings)
}
