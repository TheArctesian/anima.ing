//! The calls to the native screens. No type here has `Debug`: they hold the ticket token and what the person typed.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::Runtime;
use tauri::ipc::Channel;
use tauri::plugin::PluginHandle;

/// The native screens, each known by the number that the web view gave it.
pub struct RemoteDisplay<R: Runtime>(PluginHandle<R>);

/// The native side did not answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotDone;

/// A session's tunnel to open.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Opening {
    pub id: u32,
    /// The address of the tunnel, with the single-use token.
    pub url: String,
    pub on_event: Channel<Value>,
}

/// One thing that the web view sends.
#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Message {
    /// An instruction for the hub.
    Text { text: String },
    /// A key, as an X11 keysym.
    Key { keysym: u32, pressed: bool },
    /// Text for the clipboard of the device.
    Paste { text: String },
}

/// A rectangle of the page, in CSS pixels.
#[derive(Serialize, Deserialize)]
pub struct Area {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Serialize)]
struct Sending {
    id: u32,
    messages: Vec<Message>,
}

#[derive(Serialize)]
struct Placing {
    id: u32,
    frame: Option<Area>,
    holes: Vec<Area>,
}

#[derive(Serialize)]
struct Closing {
    id: u32,
}

impl<R: Runtime> RemoteDisplay<R> {
    pub(crate) fn new(handle: PluginHandle<R>) -> Self {
        Self(handle)
    }

    async fn call(&self, command: &str, payload: impl Serialize) -> Result<(), NotDone> {
        self.0
            .run_mobile_plugin_async::<()>(command, payload)
            .await
            .map_err(|_| NotDone)
    }

    /// Opens a tunnel; its events go to the channel.
    ///
    /// # Errors
    /// `NotDone` when the address is not a WebSocket address or the native side did not answer.
    pub async fn open(&self, opening: Opening) -> Result<(), NotDone> {
        self.call("open", opening).await
    }

    /// Sends `messages` in their order.
    ///
    /// # Errors
    /// `NotDone` when the native side did not answer.
    pub async fn send(&self, id: u32, messages: Vec<Message>) -> Result<(), NotDone> {
        self.call("send", Sending { id, messages }).await
    }

    /// Shows the screen at `frame` of the page except in `holes`; no frame hides it.
    ///
    /// # Errors
    /// `NotDone` when the native side did not answer.
    pub async fn place(
        &self,
        id: u32,
        frame: Option<Area>,
        holes: Vec<Area>,
    ) -> Result<(), NotDone> {
        self.call("place", Placing { id, frame, holes }).await
    }

    /// Ends the session and removes the screen.
    ///
    /// # Errors
    /// `NotDone` when the native side did not answer.
    pub async fn close(&self, id: u32) -> Result<(), NotDone> {
        self.call("close", Closing { id }).await
    }
}
