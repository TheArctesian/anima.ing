//! The running terminal tunnel (K4 Section 8.4).
//! One `select!` over cancel-safe branches; input waits in a bounded queue, so a slow hub slows
//! the reader of standard input, never a growing buffer.

use std::io::{self, Write};
use std::pin::Pin;

use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep_until};

use super::codec::{self, CellSize, HubMessage, Printed, Sizing};
use super::ending::{EndReason, Ending, Stop};
use crate::hub::tunnel::{Frame, Socket, TunnelError};
use crate::sessions::pace::{Due, Pace};

pub struct Streams<'a> {
    pub keys: mpsc::Receiver<Vec<u8>>,
    pub screen: Screen<'a>,
    pub stop: Pin<Box<dyn Future<Output = ()> + Send + 'a>>,
}

/// Where the device's output goes, unchanged (it is the operator's terminal by design).
pub enum Screen<'a> {
    Terminal {
        sizes: watch::Receiver<CellSize>,
        output: &'a mut (dyn Write + Send),
    },
    /// A command has no terminal, so its two outputs stay apart (K4 Section 8.8).
    Command {
        output: &'a mut (dyn Write + Send),
        errors: &'a mut (dyn Write + Send),
    },
}

impl Screen<'_> {
    fn print(&mut self, frame: &[u8]) -> io::Result<()> {
        let (to, bytes) = match self {
            Self::Terminal { output, .. } => (output, frame),
            Self::Command { output, errors } => match codec::printed(frame) {
                Some(Printed::Output(bytes)) => (output, bytes),
                Some(Printed::Errors(bytes)) => (errors, bytes),
                None => return Ok(()),
            },
        };
        to.write_all(bytes)?;
        to.flush()
    }

    /// The next size of the terminal; `None` when no more come. Cancel safe.
    async fn resized(&mut self) -> Option<CellSize> {
        match self {
            Self::Terminal { sizes, .. } => {
                sizes.changed().await.ok()?;
                Some(*sizes.borrow_and_update())
            }
            Self::Command { .. } => None,
        }
    }
}

enum Turn {
    Frame(Result<Frame, TunnelError>),
    Keys(Option<Vec<u8>>),
    Size(Option<CellSize>),
    Due,
    Stop,
}

struct Link<'s> {
    socket: &'s mut Socket,
    pace: Pace,
    sizing: Sizing,
    said: Option<EndReason>,
    exit: Option<u32>,
    keys_open: bool,
    sizes_open: bool,
}

pub async fn relay(socket: &mut Socket, mut streams: Streams<'_>) -> Ending {
    let mut link = Link {
        socket,
        pace: Pace::new(Instant::now()),
        sizing: Sizing::default(),
        said: None,
        exit: None,
        keys_open: true,
        sizes_open: true,
    };
    if let Screen::Terminal { sizes, .. } = &mut streams.screen {
        let first = *sizes.borrow_and_update();
        if let Err((stop, close)) = link.size(first).await {
            return link.ending(stop, close);
        }
    }
    loop {
        let turn = tokio::select! {
            frame = link.socket.recv() => Turn::Frame(frame),
            keys = streams.keys.recv(), if link.keys_open => Turn::Keys(keys),
            size = streams.screen.resized(), if link.sizes_open => Turn::Size(size),
            () = sleep_until(link.pace.next()) => Turn::Due,
            () = &mut streams.stop => Turn::Stop,
        };
        if let Err((stop, close)) = link.take(turn, &mut streams.screen).await {
            return link.ending(stop, close);
        }
    }
}

type Step = Result<(), (Stop, Option<u16>)>;

impl Link<'_> {
    const fn ending(&self, stop: Stop, close: Option<u16>) -> Ending {
        Ending {
            stop,
            said: self.said,
            close,
            exit: self.exit,
        }
    }

    async fn take(&mut self, turn: Turn, screen: &mut Screen<'_>) -> Step {
        match turn {
            Turn::Frame(frame) => self.on_frame(frame, screen),
            Turn::Keys(Some(bytes)) => self.input(&bytes).await,
            Turn::Keys(None) => self.input_ended(screen).await,
            Turn::Size(Some(size)) => self.size(size).await,
            Turn::Size(None) => {
                self.sizes_open = false;
                Ok(())
            }
            Turn::Due => self.on_due().await,
            Turn::Stop => Err((Stop::Left, None)),
        }
    }

    /// Only a command is told that its input ended: a shell goes on to print.
    async fn input_ended(&mut self, screen: &Screen<'_>) -> Step {
        self.keys_open = false;
        match screen {
            Screen::Command { .. } => self.text(codec::EOF).await,
            Screen::Terminal { .. } => Ok(()),
        }
    }

    fn on_frame(&mut self, frame: Result<Frame, TunnelError>, screen: &mut Screen<'_>) -> Step {
        self.pace.heard(Instant::now());
        match frame {
            Ok(Frame::Binary(bytes)) => screen.print(&bytes).map_err(|_| (Stop::Left, None)),
            Ok(Frame::Text(text)) => {
                match codec::decode(&text) {
                    Some(HubMessage::End(reason)) => self.said = Some(reason),
                    Some(HubMessage::Exit(status)) => self.exit = Some(status),
                    Some(HubMessage::Ping) | None => {}
                }
                Ok(())
            }
            Ok(Frame::Alive) => Ok(()),
            Ok(Frame::Closed(code)) => Err((Stop::Closed, code)),
            Err(_) => Err((Stop::Lost, None)),
        }
    }

    async fn input(&mut self, bytes: &[u8]) -> Step {
        for frame in codec::input_frames(bytes) {
            self.socket
                .send_binary(frame)
                .await
                .map_err(|_| (Stop::Lost, None))?;
        }
        self.pace.sent(Instant::now());
        Ok(())
    }

    async fn size(&mut self, size: CellSize) -> Step {
        match self.sizing.update(size) {
            Some(message) => self.text(&message).await,
            None => Ok(()),
        }
    }

    async fn on_due(&mut self) -> Step {
        match self.pace.due(Instant::now()) {
            Some(Due::Ping) => self.text(codec::PING).await,
            Some(Due::Lost) => Err((Stop::Lost, None)),
            None => Ok(()),
        }
    }

    async fn text(&mut self, text: &str) -> Step {
        self.socket
            .send_text(text)
            .await
            .map_err(|_| (Stop::Lost, None))?;
        self.pace.sent(Instant::now());
        Ok(())
    }
}
