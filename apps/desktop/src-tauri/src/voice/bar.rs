//! The bar at the bottom of the screen (VOC-003, VOC-046). Its page has no commands of the shell: the shell gives it one
//! line to show, and its buttons are addresses that the shell reads and never opens.

use std::sync::Mutex;

use serde::Serialize;
use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager as _, Monitor, WebviewUrl,
    WebviewWindowBuilder, webview::PageLoadEvent,
};
use tauri_plugin_log::log;
use zeroize::Zeroizing;

use super::{Voice, held, turn};

const LABEL: &str = "voice-bar";
const PAGE: &str = "voice-bar/index.html";
/// The scheme of the two buttons.
const BUTTONS: &str = "anima-voice";
const WIDTH: f64 = 620.0;
const HEIGHT: f64 = 58.0;
/// From the lower edge of the screen that has the pointer.
const ABOVE_EDGE: f64 = 40.0;

/// The line on the bar now, as the page reads it. It can hold words, so it is wiped when it goes.
#[derive(Default)]
pub struct Shown(Mutex<Option<Zeroizing<String>>>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Live,
    Work,
    Heard,
    Bad,
}

#[derive(Debug, Serialize)]
pub struct Line<'a> {
    kind: Kind,
    text: &'a str,
    detail: &'a str,
}

impl<'a> Line<'a> {
    pub const fn live() -> Self {
        Self {
            kind: Kind::Live,
            text: "Listening",
            detail: "",
        }
    }

    pub const fn work() -> Self {
        Self {
            kind: Kind::Work,
            text: "Reading your words",
            detail: "",
        }
    }

    /// Nothing acts on the words before the tasks VC2 and VC3 of voice-control-plan.md, so the bar says so.
    pub const fn heard(words: &'a str) -> Self {
        Self {
            kind: Kind::Heard,
            text: words,
            detail: "Anima cannot press controls yet.",
        }
    }

    pub const fn bad(text: &'a str) -> Self {
        Self {
            kind: Kind::Bad,
            text,
            detail: "",
        }
    }
}

fn give(window: &tauri::WebviewWindow, line: &str) {
    let script = Zeroizing::new(format!("window.show({line})"));
    if window.eval(script.as_str()).is_err() {
        log::warn!("the voice bar did not take its line");
    }
}

pub fn show(app: &AppHandle, voice: &Voice, line: &Line<'_>) {
    let Ok(text) = serde_json::to_string(line).map(Zeroizing::new) else {
        return;
    };
    *held(&voice.0.bar.0) = Some(text.clone());
    if let Some(window) = app.get_webview_window(LABEL) {
        return give(&window, &text);
    }
    let (handle, shared) = (app.clone(), voice.clone());
    // macOS makes windows on the main thread.
    let made = app.run_on_main_thread(move || {
        let wanted = held(&shared.0.bar.0).is_some();
        if wanted && handle.get_webview_window(LABEL).is_none() && open(&handle, &shared).is_err() {
            log::warn!("the voice bar did not open");
        }
    });
    if made.is_err() {
        log::warn!("the voice bar did not open: the app is closing");
    }
}

/// Closes the window, so that a bar that nobody sees does not keep the application open.
pub fn hide(app: &AppHandle, voice: &Voice) {
    held(&voice.0.bar.0).take();
    if let Some(window) = app.get_webview_window(LABEL)
        && window.destroy().is_err()
    {
        log::warn!("the voice bar did not close");
    }
}

fn open(app: &AppHandle, voice: &Voice) -> tauri::Result<()> {
    let place = here(app)?.map(|monitor| above_edge(&monitor));
    let (clicked, shared) = (app.clone(), voice.clone());
    let loaded = voice.clone();
    let mut window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App(PAGE.into()))
        .title("Voice control")
        .inner_size(WIDTH, HEIGHT)
        .decorations(false)
        .resizable(false)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .skip_taskbar(true)
        .accept_first_mouse(true)
        .focused(false)
        .on_navigation(move |address| {
            if address.scheme() != BUTTONS {
                return address.path().ends_with(PAGE);
            }
            let (app, voice, button) = (clicked.clone(), shared.clone(), address.path().to_owned());
            // The web view still decides about this address, so nothing may close it here.
            tauri::async_runtime::spawn(async move {
                match button.as_str() {
                    "stop" => turn::cancel(&app, &voice),
                    "dismiss" => hide(&app, &voice),
                    _ => {}
                }
            });
            false
        })
        .on_page_load(move |window, load| {
            if load.event() == PageLoadEvent::Finished
                && let Some(line) = held(&loaded.0.bar.0).clone()
            {
                give(&window, &line);
            }
        });
    if let Some(place) = place {
        window = window.position(place.x, place.y);
    }
    window.build().map(drop)
}

fn here(app: &AppHandle) -> tauri::Result<Option<Monitor>> {
    let pointer = app.cursor_position()?;
    match app.monitor_from_point(pointer.x, pointer.y)? {
        Some(monitor) => Ok(Some(monitor)),
        None => app.primary_monitor(),
    }
}

fn above_edge(monitor: &Monitor) -> LogicalPosition<f64> {
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let corner: LogicalPosition<f64> = area.position.to_logical(scale);
    let size: LogicalSize<f64> = area.size.to_logical(scale);
    LogicalPosition::new(
        corner.x + (size.width - WIDTH) / 2.0,
        corner.y + size.height - HEIGHT - ABOVE_EDGE,
    )
}
