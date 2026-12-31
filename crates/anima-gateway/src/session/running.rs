use tokio::io::WriteHalf;
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep_until};

use super::hub::{Heard, Hub, write_unless_stalled};
use super::input::{Clipboard, Input, copy_to_client};
use super::opening::{Allowed, Connection, Opened, refuse};
use super::picture::Picture;
use super::{Ended, Settings, status};
use crate::vnc::{self, Event, Monitor, requests};

const READ_BYTES: usize = 64 * 1024;
/// Small, so a device that sends faster than the session draws is held back by TCP.
const WAITING_READS: usize = 4;

/// How the device sends its screen.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Updates {
    /// After each request: the gateway asks again when an update has come, so at most one update
    /// comes in each round trip.
    OnRequest,
    /// Each change, without a request (rfbproto, `ContinuousUpdates`). The device sends no faster
    /// than the gateway answers its fences.
    Continuous,
    /// The device stopped them: the gateway asks after each update again, and does not turn them on
    /// a second time, so a device that answers each start with a stop cannot hold it in a loop.
    Stopped,
}

struct Running<'a, S> {
    hub: &'a mut Hub<S>,
    to_device: WriteHalf<Connection>,
    allowed: Allowed,
    write_wait: std::time::Duration,
    reader: JoinHandle<()>,
    device: vnc::Device,
    picture: Picture,
    clipboard: Clipboard,
    resized: bool,
    updates: Updates,
    monitors: Vec<Monitor>,
    display: Option<u32>,
}

pub(super) async fn run<S>(hub: &mut Hub<S>, opened: Opened, settings: &Settings) -> Ended
where
    S: AsyncRead + AsyncWrite + Send + 'static,
{
    let Opened {
        allowed,
        device,
        size,
    } = opened;
    let Ok(picture) = Picture::new(size, &allowed, settings.pace) else {
        return refuse(hub, status::UPSTREAM_ERROR, Ended::DeviceFault).await;
    };
    let (mut from_device, to_device) = tokio::io::split(device);
    let (read, mut reads) = mpsc::channel::<Vec<u8>>(WAITING_READS);
    let reader = tokio::spawn(async move {
        let mut buffer = vec![0; READ_BYTES];
        while let Ok(count @ 1..) = from_device.read(&mut buffer).await {
            if read.send(buffer[..count].to_vec()).await.is_err() {
                return;
            }
        }
    });
    let mut running = Running {
        hub,
        to_device,
        allowed,
        write_wait: settings.write_wait,
        reader,
        device: vnc::Device::default(),
        picture,
        clipboard: Clipboard::default(),
        resized: false,
        updates: Updates::OnRequest,
        monitors: Vec::new(),
        display: None,
    };
    if running.ask_for_update(false).await.is_err() {
        return Ended::ByDevice;
    }
    loop {
        if let Err(ended) = running.turn(&mut reads).await {
            return ended;
        }
    }
}

impl<S> Drop for Running<'_, S> {
    fn drop(&mut self) {
        self.reader.abort();
    }
}

impl<S> Running<'_, S>
where
    S: AsyncRead + AsyncWrite + Send + 'static,
{
    async fn turn(&mut self, reads: &mut mpsc::Receiver<Vec<u8>>) -> Result<(), Ended> {
        let due = self.picture.due().filter(|_| !self.hub.sends_frame());
        tokio::select! {
            heard = self.hub.turn() => match heard {
                Heard::Instruction(instruction, at) => self.on_client(&instruction, at).await?,
                Heard::FrameSent => {}
                Heard::Gone => return Err(Ended::ByHub),
            },
            bytes = reads.recv() => match bytes {
                Some(bytes) => self.on_device(&bytes).await?,
                None => return Err(self.device_left().await),
            },
            done = self.picture.encoded() => self.picture.send_encoded(self.hub, done),
            () = sleep_until(due.unwrap_or_else(Instant::now)), if due.is_some() => {}
        }
        self.picture.start_frame(self.hub).await
    }

    /// The device closed: the client is told, as guacd tells it.
    async fn device_left(&mut self) -> Ended {
        let disconnect = guac_protocol::Instruction::new("disconnect", Vec::<String>::new());
        let _ = self.hub.send(&[disconnect]).await;
        Ended::ByDevice
    }

    /// A device that takes no byte within the write limit ends the session, so it cannot hold it.
    async fn write(&mut self, message: &[u8]) -> Result<(), Ended> {
        write_unless_stalled(&mut self.to_device, message, self.write_wait)
            .await
            .map_err(|_| Ended::ByDevice)
    }

    fn screen_size(&self) -> (u16, u16) {
        let side = |side: usize| u16::try_from(side).unwrap_or(u16::MAX);
        let screen = &self.picture.screen;
        (side(screen.width()), side(screen.height()))
    }

    async fn ask_for_update(&mut self, incremental: bool) -> Result<(), Ended> {
        let (width, height) = self.screen_size();
        self.write(&requests::update(incremental, width, height))
            .await
    }

    /// Asks for each change of the whole screen; again after a new size, which the area must follow.
    async fn ask_for_each_change(&mut self) -> Result<(), Ended> {
        let (width, height) = self.screen_size();
        self.write(&requests::continuous_updates(width, height))
            .await
    }

    /// A device that can send without requests says so with its first stop; a later stop returns
    /// to requests.
    async fn on_updates_stopped(&mut self) -> Result<(), Ended> {
        match self.updates {
            Updates::OnRequest => {
                self.updates = Updates::Continuous;
                self.ask_for_each_change().await
            }
            Updates::Continuous => {
                self.updates = Updates::Stopped;
                self.ask_for_update(true).await
            }
            Updates::Stopped => Ok(()),
        }
    }

    /// After each update: the next request, or with continuous updates the whole of a new screen.
    async fn on_updated(&mut self) -> Result<(), Ended> {
        let all = std::mem::take(&mut self.resized);
        if self.updates != Updates::Continuous {
            return self.ask_for_update(!all).await;
        }
        if all {
            self.ask_for_update(false).await?;
            self.ask_for_each_change().await?;
        }
        Ok(())
    }

    async fn on_device(&mut self, bytes: &[u8]) -> Result<(), Ended> {
        let Ok(events) = self.device.receive(bytes, &mut self.picture.screen) else {
            return Err(refuse(self.hub, status::UPSTREAM_ERROR, Ended::DeviceFault).await);
        };
        for event in events {
            match event {
                Event::Resized => {
                    self.resized = true;
                    self.replace_monitors(Vec::new());
                }
                Event::Displays { monitors, resized } => {
                    self.resized |= resized;
                    self.replace_monitors(monitors);
                }
                Event::Updated => self.on_updated().await?,
                Event::UpdatesStopped => self.on_updates_stopped().await?,
                Event::FenceAnswer(answer) => self.write(&answer).await?,
                Event::Clipboard(text) if self.allowed.copy => {
                    self.hub
                        .send(&copy_to_client(&text))
                        .await
                        .map_err(|_| Ended::ByHub)?;
                }
                Event::Clipboard(_) | Event::Bell => {}
            }
        }
        Ok(())
    }

    fn replace_monitors(&mut self, monitors: Vec<Monitor>) {
        if self.monitors == monitors {
            return;
        }
        self.monitors = monitors;
        self.show_display(self.display);
    }

    fn show_display(&mut self, display: Option<u32>) {
        let monitor = self
            .monitors
            .iter()
            .find(|screen| Some(screen.id) == display);
        self.display = monitor.map(|screen| screen.id);
        let active = self
            .display
            .map_or_else(|| "all".to_owned(), |id| id.to_string());
        let ids = self.monitors.iter().map(|screen| screen.id.to_string());
        let layout =
            guac_protocol::Instruction::new("displays", std::iter::once(active).chain(ids));
        self.picture
            .show_display(monitor.map(|screen| screen.area), layout);
    }

    /// `at` is when the instruction came.
    async fn on_client(
        &mut self,
        instruction: &guac_protocol::Instruction,
        at: Instant,
    ) -> Result<(), Ended> {
        match self.clipboard.read(instruction) {
            Input::Key { keysym, pressed } => self.write(&requests::key(keysym, pressed)).await,
            Input::Pointer { x, y, buttons } => {
                if self.picture.switching_display() && buttons != 0 {
                    return Ok(());
                }
                let (x, y) = self.picture.to_device((x, y));
                self.write(&requests::pointer(buttons, x, y)).await
            }
            Input::Display(display) => {
                if self.monitors.len() > 1 {
                    self.show_display(display);
                }
                Ok(())
            }
            Input::View(width, height) => {
                self.picture.set_view((width, height));
                Ok(())
            }
            Input::Paste(text) if self.allowed.paste => {
                self.write(&requests::cut_text(&text)).await
            }
            Input::Drawn(timestamp) => {
                self.picture.drawn(&timestamp, at);
                Ok(())
            }
            Input::Preset(preset) => {
                self.picture.set_preset(preset);
                Ok(())
            }
            Input::NoVideo => {
                self.picture.stop_video();
                Ok(())
            }
            Input::Disconnect => Err(Ended::ByHub),
            Input::Paste(_) | Input::Nothing => Ok(()),
        }
    }
}
