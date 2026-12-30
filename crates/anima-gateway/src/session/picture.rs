//! The picture a session sends, as frames no faster than the client draws them.

use std::time::Duration;

use guac_protocol::Instruction;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::task::JoinHandle;
use tokio::time::Instant;

use super::hub::Hub;
use super::opening::{Allowed, refuse};
use super::{Ended, status};
use crate::frames::mixed::{Encoded, Made, Mixed, Showing};
use crate::frames::{self, Formats, FrameError, Next, Pace, Pacing, Preset, Rate};
use crate::screen::{Area, BadSize, Screen};
use crate::view::{Moves, View};

pub(super) struct Picture {
    pub(super) screen: Screen,
    view: View,
    pacing: Pacing,
    /// The rate and the frames of a client that decodes video; the others get pictures only.
    rate: Rate,
    mixed: Mixed,
    encoding: Option<Encoding>,
    /// What the client draws, and the formats of the pictures: those narrowed by the preset.
    client: Formats,
    formats: Formats,
    /// The gateway's own limits of the frames, before the preset (RA-069).
    pace: Pace,
    started: Instant,
    after_frame: Option<Instruction>,
}

/// A frame of video whose access unit is made beside the session, so a key does not wait for it.
struct Encoding {
    work: JoinHandle<Result<Encoded, FrameError>>,
    started: Duration,
    after_frame: Option<Instruction>,
}

/// An [`Encoding`] whose work is done; without a frame when the encoder failed.
pub(super) struct Done {
    encoded: Option<Encoded>,
    started: Duration,
    after_frame: Option<Instruction>,
}

/// A frame to send that was started at `started`, without its `sync`.
struct Ready {
    frame: Vec<Instruction>,
    started: Duration,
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
            rate: Rate::new(allowed.preset.most_rate()),
            mixed: Mixed::new(),
            encoding: None,
            client: allowed.formats,
            formats: allowed.preset.formats(allowed.formats),
            pace,
            started: Instant::now(),
            after_frame: None,
        })
    }

    /// When the next frame may go. One that the client holds back goes after the client's next `sync` instruction,
    /// and one behind an unfinished one when that is done.
    pub(super) fn due(&self) -> Option<Instant> {
        if self.encoding.is_some() {
            return None;
        }
        let now = self.started.elapsed();
        let wanted = self.wanted(now)?;
        match self.next(now) {
            Next::At(time) => Some(self.started + time.max(wanted)),
            Next::Now if wanted > now => Some(self.started + wanted),
            _ => None,
        }
    }

    /// Since when, or from when, there is something to send.
    fn wanted(&self, now: Duration) -> Option<Duration> {
        if self.view.has_changes(&self.screen) {
            Some(now)
        } else {
            self.mixed.due()
        }
    }

    fn next(&self, now: Duration) -> Next {
        self.pacing.next(now).and(self.rate.next(now))
    }

    /// The client's answer to the frame of `timestamp`, which came at `at`.
    pub(super) fn drawn(&mut self, timestamp: &str, at: Instant) {
        let now = at.saturating_duration_since(self.started);
        self.rate.answered(timestamp, now);
        if let Some(shortest) = self.rate.shortest() {
            self.pacing.set_shortest(shortest);
        }
        self.pacing.answered(timestamp, now);
    }

    /// The client switched the preset (RA-069): the next frames take its formats and limits.
    pub(super) fn set_preset(&mut self, preset: Preset) {
        self.formats = preset.formats(self.client);
        self.pacing.set_pace(preset.pace(self.pace));
        self.rate.set_most(preset.most_rate());
    }

    /// The client cannot decode the video, or the gateway cannot encode it: pictures from here on.
    pub(super) fn stop_video(&mut self) {
        self.client.video = false;
        self.formats.video = false;
        self.screen.forget_what_was_told();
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
        let encoding = self.encoding.as_ref();
        self.after_frame.is_some() || encoding.is_some_and(|frame| frame.after_frame.is_some())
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
        if hub.sends_frame() || self.encoding.is_some() {
            return Ok(());
        }
        let now = self.started.elapsed();
        if self.wanted(now).is_some_and(|wanted| wanted <= now) && self.next(now) == Next::Now {
            match self.make(now) {
                Ok(Made::Frame(frame)) => {
                    let after_frame = self.after_frame.take();
                    let ready = Ready {
                        frame,
                        started: now,
                        after_frame,
                    };
                    self.send(hub, ready);
                }
                Ok(Made::Started(started)) => {
                    self.encoding = Some(Encoding {
                        work: tokio::task::spawn_blocking(move || started.encode()),
                        started: now,
                        after_frame: self.after_frame.take(),
                    });
                }
                Err(FrameError::Video(_)) => self.stop_video(),
                Err(_) => return Err(refuse(hub, status::SERVER_ERROR, Ended::Fault).await),
            }
        } else if let Some(lag) = self.pacing.report(now) {
            hub.start_frame(&[frames::lag(lag)]);
        }
        Ok(())
    }

    fn make(&mut self, now: Duration) -> Result<Made, FrameError> {
        let moves = if self.formats.video {
            Moves::Near
        } else {
            Moves::Exact
        };
        let (shown, changes) = self.view.take_changes(&mut self.screen, moves);
        let showing = Showing {
            screen: shown,
            formats: self.formats,
            rate: &self.rate,
            now,
        };
        self.mixed.make(&changes, showing)
    }

    /// Waits for the access unit of the frame that was started; for ever when there is none. Safe to drop while
    /// waiting.
    pub(super) async fn encoded(&mut self) -> Done {
        let encoded = match &mut self.encoding {
            Some(encoding) => (&mut encoding.work).await,
            None => std::future::pending().await,
        };
        let encoding = self.encoding.take();
        Done {
            encoded: encoded.ok().and_then(Result::ok),
            started: encoding
                .as_ref()
                .map_or(Duration::ZERO, |frame| frame.started),
            after_frame: encoding.and_then(|frame| frame.after_frame),
        }
    }

    pub(super) fn send_encoded<S>(&mut self, hub: &mut Hub<S>, done: Done)
    where
        S: AsyncRead + AsyncWrite + Send + 'static,
    {
        if let Some(encoded) = done.encoded {
            let ready = Ready {
                frame: self.mixed.take_back(encoded),
                started: done.started,
                after_frame: done.after_frame,
            };
            self.send(hub, ready);
        } else {
            self.after_frame = self.after_frame.take().or(done.after_frame);
            self.stop_video();
        }
    }

    fn send<S>(&mut self, hub: &mut Hub<S>, ready: Ready)
    where
        S: AsyncRead + AsyncWrite + Send + 'static,
    {
        let now = self.started.elapsed();
        let mut sent: Vec<_> = self
            .pacing
            .report(now)
            .map(frames::lag)
            .into_iter()
            .collect();
        sent.extend(ready.frame);
        let timestamp = self.pacing.sent(ready.started, now);
        sent.push(frames::sync(timestamp));
        if self.formats.video {
            self.rate.sent(timestamp, frames::bytes(&sent));
        }
        sent.extend(ready.after_frame);
        hub.start_frame(&sent);
    }
}
