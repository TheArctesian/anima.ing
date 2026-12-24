//! The picture a session sends, as frames no faster than the client draws them.

use guac_protocol::Instruction;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::time::Instant;

use super::hub::Hub;
use super::opening::{Allowed, refuse};
use super::{Ended, status};
use crate::frames::{self, Formats, Next, Pace, Pacing, Preset};
use crate::screen::{Area, BadSize, Screen};
use crate::view::View;

pub(super) struct Picture {
    pub(super) screen: Screen,
    view: View,
    pacing: Pacing,
    /// What the client draws, and the formats of the pictures: those narrowed by the preset.
    client: Formats,
    formats: Formats,
    /// The gateway's own limits of the frames, before the preset (RA-069).
    pace: Pace,
    started: Instant,
    after_frame: Option<Instruction>,
}

impl Picture {
    pub(super) fn new(
        size: (usize, usize),
        allowed: &Allowed,
        pace: Pace,
    ) -> Result<Self, BadSize> {
        let screen = Screen::new(size.0, size.1)?;
        Ok(Self {
            view: View::new(&screen, allowed.view),
            screen,
            pacing: Pacing::new(allowed.preset.pace(pace)),
            client: allowed.formats,
            formats: allowed.preset.formats(allowed.formats),
            pace,
            started: Instant::now(),
            after_frame: None,
        })
    }

    /// A frame that the client holds back goes after the client's next `sync` instruction.
    pub(super) fn due(&self) -> Option<Instant> {
        match self.pacing.next(self.started.elapsed()) {
            Next::At(time) if self.view.has_changes(&self.screen) => Some(self.started + time),
            _ => None,
        }
    }

    pub(super) fn drawn(&mut self, timestamp: &str) {
        self.pacing.answered(timestamp, self.started.elapsed());
    }

    /// The client switched the preset (RA-069): the next frames take its formats and limits.
    pub(super) fn set_preset(&mut self, preset: Preset) {
        self.formats = preset.formats(self.client);
        self.pacing.set_pace(preset.pace(self.pace));
    }

    pub(super) fn set_view(&mut self, view: (usize, usize)) {
        self.view.set_client(view, &mut self.screen);
    }

    pub(super) fn show_display(&mut self, area: Option<Area>, layout: Instruction) {
        self.view.set_region(area, &mut self.screen);
        self.screen.forget_what_was_told();
        self.after_frame = Some(layout);
    }

    pub(super) fn switching_display(&self) -> bool {
        self.after_frame.is_some()
    }

    pub(super) fn to_device(&self, at: (usize, usize)) -> (u16, u16) {
        let (x, y) = self.view.to_device(at, &self.screen);
        let on_wire = |at: usize| u16::try_from(at).unwrap_or(u16::MAX);
        (on_wire(x), on_wire(y))
    }

    /// Starts the next frame when one may go, with the report of the client's lag when one is due (RA-067).
    /// While a frame is on its way, the changes wait: the next frame then holds only the newest pixels.
    pub(super) async fn start_frame<S>(&mut self, hub: &mut Hub<S>) -> Result<(), Ended>
    where
        S: AsyncRead + AsyncWrite + Send + 'static,
    {
        if hub.sends_frame() {
            return Ok(());
        }
        let now = self.started.elapsed();
        let mut sent: Vec<Instruction> = self
            .pacing
            .report(now)
            .map(frames::lag)
            .into_iter()
            .collect();
        let timestamp = if self.view.has_changes(&self.screen) {
            self.pacing.send(now)
        } else {
            None
        };
        if let Some(timestamp) = timestamp {
            let (shown, changes) = self.view.take_changes(&mut self.screen);
            let Ok(frame) = frames::frame(shown, &changes, self.formats, timestamp) else {
                return Err(refuse(hub, status::SERVER_ERROR, Ended::Fault).await);
            };
            sent.extend(frame);
            sent.extend(self.after_frame.take());
        }
        if !sent.is_empty() {
            hub.start_frame(&sent);
        }
        Ok(())
    }
}
