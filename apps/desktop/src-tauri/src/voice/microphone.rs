//! The conversation with the one program that can use the microphone (VOC-041).

use std::{
    os::unix::net::{UnixListener, UnixStream},
    path::Path,
    process::Command,
    sync::mpsc::{Receiver, RecvTimeoutError, channel},
    thread,
    time::{Duration, Instant},
};

use anima_microphone::{
    caller::{self, Expected},
    message::{Order, Permission, Reply},
};
use zeroize::Zeroizing;

use super::{error::VoiceError, place};
use crate::user_folders;

const OPENER: &str = "/usr/bin/open";
const START_WAIT: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(10);
const ANSWER_WAIT: Duration = Duration::from_secs(3);
/// The person reads the question of macOS and decides.
const ASK_WAIT: Duration = Duration::from_secs(300);

/// The running program. Dropping it closes the connection, and the program then ends.
pub struct Microphone {
    stream: UnixStream,
    replies: Receiver<Reply>,
}

impl Microphone {
    /// Starts the program through macOS, not as a child: only then the microphone right is its own.
    ///
    /// # Errors
    /// [`VoiceError`] when it is not carried, does not start or is not ours.
    pub fn start() -> Result<Self, VoiceError> {
        let failed = |_| VoiceError::MicrophoneProgram;
        let application = user_folders::of_channel(user_folders::channel())
            .ok_or(VoiceError::MicrophoneProgram)?;
        let folder = place::folder(&application).map_err(failed)?;
        let program = place::here(&folder)?;
        let socket = folder.join("s");
        // A socket that an earlier run left.
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).map_err(failed)?;
        let connected = open(&program, &socket).and_then(|()| accept(&listener));
        let _ = std::fs::remove_file(&socket);
        let stream = connected?;
        if !caller::is(&stream, Expected::Microphone) {
            return Err(VoiceError::MicrophoneProgram);
        }
        Self::over(stream).map_err(failed)
    }

    pub(super) fn over(stream: UnixStream) -> std::io::Result<Self> {
        let mut from = stream.try_clone()?;
        let (send, replies) = channel();
        thread::spawn(move || {
            while let Ok(Some(reply)) = Reply::read(&mut from) {
                if send.send(reply).is_err() {
                    break;
                }
            }
        });
        Ok(Self { stream, replies })
    }

    fn order(&mut self, order: Order) -> Result<(), VoiceError> {
        order
            .write(&mut self.stream)
            .map_err(|_| VoiceError::MicrophoneProgram)
    }

    fn told(&mut self, order: Order, wait: Duration) -> Result<Permission, VoiceError> {
        self.order(order)?;
        match self.replies.recv_timeout(wait) {
            Ok(Reply::Permission(permission)) => Ok(permission),
            _ => Err(VoiceError::MicrophoneProgram),
        }
    }

    /// macOS shows nothing.
    ///
    /// # Errors
    /// [`VoiceError::MicrophoneProgram`] when the program does not answer.
    pub fn permission(&mut self) -> Result<Permission, VoiceError> {
        self.told(Order::Tell, ANSWER_WAIT)
    }

    /// macOS asks the person, one time only.
    ///
    /// # Errors
    /// [`VoiceError::MicrophoneProgram`] when the program does not answer.
    pub fn ask(&mut self) -> Result<Permission, VoiceError> {
        self.told(Order::Ask, ASK_WAIT)
    }

    /// Opens the microphone.
    ///
    /// # Errors
    /// [`VoiceError::MicrophoneOff`] without the permission.
    pub fn record(&mut self) -> Result<(), VoiceError> {
        if self.permission()? != Permission::Allowed {
            return Err(VoiceError::MicrophoneOff);
        }
        self.order(Order::Start)
    }

    /// Closes the microphone and gives what it heard.
    ///
    /// # Errors
    /// [`VoiceError::NoMicrophone`] when it did not open.
    pub fn finish(&mut self) -> Result<Zeroizing<Vec<u8>>, VoiceError> {
        self.order(Order::Stop)?;
        let end = Instant::now() + ANSWER_WAIT;
        let mut heard = Zeroizing::new(Vec::new());
        let mut opened = true;
        loop {
            match self
                .replies
                .recv_timeout(end.saturating_duration_since(Instant::now()))
            {
                Ok(Reply::Samples(samples)) => append(&mut heard, &samples),
                Ok(Reply::NotOpened) => opened = false,
                Ok(Reply::Stopped) if opened => return Ok(heard),
                Ok(Reply::Stopped) => return Err(VoiceError::NoMicrophone),
                Ok(Reply::Permission(_)) => {}
                Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => {
                    return Err(VoiceError::MicrophoneProgram);
                }
            }
        }
    }
}

/// A vector that grows leaves its old memory as it was, so the audio moves to new memory and the old one is wiped.
fn append(heard: &mut Zeroizing<Vec<u8>>, samples: &[u8]) {
    let length = heard.len() + samples.len();
    if length > heard.capacity() {
        let mut larger = Zeroizing::new(Vec::with_capacity(length.max(1 << 20) * 2));
        larger.extend_from_slice(heard);
        *heard = larger;
    }
    heard.extend_from_slice(samples);
}

fn open(program: &Path, socket: &Path) -> Result<(), VoiceError> {
    Command::new(OPENER)
        .args(["-g", "-n"])
        .arg(program)
        .arg("--args")
        .arg(socket)
        .env_clear()
        .status()
        .ok()
        .filter(std::process::ExitStatus::success)
        .map(drop)
        .ok_or(VoiceError::MicrophoneProgram)
}

fn accept(listener: &UnixListener) -> Result<UnixStream, VoiceError> {
    let failed = |_| VoiceError::MicrophoneProgram;
    listener.set_nonblocking(true).map_err(failed)?;
    let end = Instant::now() + START_WAIT;
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                stream.set_nonblocking(false).map_err(failed)?;
                return Ok(stream);
            }
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < end =>
            {
                thread::sleep(POLL);
            }
            Err(_) => return Err(VoiceError::MicrophoneProgram),
        }
    }
}
