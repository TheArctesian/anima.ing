//! Bounded, nonblocking terminal I/O and process lifetime, away from the runner's call loop.

use std::os::fd::OwnedFd;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use rustix::io::Errno;
use rustix::process::{Pid, Signal, WaitId, WaitIdOptions};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::process::Child;
use tokio::sync::mpsc;

use super::{
    Registration, ScriptCompletion, TerminalKey, launch,
    lifecycle::{StopReason, StopSignal},
    session::{Control, Output},
};

const ACTIVE: Duration = Duration::from_millis(16);
const IDLE: Duration = Duration::from_millis(125);

pub(super) struct Worker {
    pub child: Child,
    pub script: Option<Vec<u8>>,
    pub master: OwnedFd,
    pub output: Arc<Mutex<Output>>,
    pub commands: mpsc::Receiver<Control>,
    pub close: Arc<StopSignal>,
    pub registration: Option<Registration>,
    pub report: Option<(TerminalKey, mpsc::Sender<ScriptCompletion>)>,
}

impl Worker {
    pub async fn run(mut self) {
        let leader = self
            .child
            .id()
            .and_then(|pid| i32::try_from(pid).ok())
            .and_then(Pid::from_raw);
        let ready = self.ready().await;
        let (natural, reason) = if let (true, Some(leader)) = (ready, leader) {
            let natural = self.relay_until_revoked(leader).await;
            let reason = self.close.reason();
            stop_group(leader).await;
            (natural, reason)
        } else {
            (false, self.close.reason())
        };
        let _ = self.child.start_kill();
        let code = self
            .child
            .wait()
            .await
            .ok()
            .and_then(|status| status.code());
        self.drain();
        self.output
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .ended = true;
        if let Some((key, route)) = self.report.take() {
            let _ = route
                .send(ScriptCompletion {
                    key,
                    status: reason.result(natural, code),
                })
                .await;
        }
    }

    async fn relay_until_revoked(&mut self, leader: Pid) -> bool {
        if let Some(registration) = self.registration.take() {
            tokio::select! {
                natural = self.relay(leader) => natural,
                () = registration.until_revoked() => {
                    self.close.request(StopReason::Revoked);
                    false
                },
            }
        } else {
            self.relay(leader).await
        }
    }

    async fn ready(&mut self) -> bool {
        if let Some(script) = self.script.take() {
            let Some(mut input) = self.child.stdin.take() else {
                return false;
            };
            if !matches!(
                tokio::time::timeout(Duration::from_secs(3), input.write_all(&script)).await,
                Ok(Ok(()))
            ) {
                return false;
            }
        }
        let Some(mut channel) = self.child.stdout.take() else {
            return false;
        };
        let mut receipt = [0; launch::READY.len()];
        matches!(
            tokio::time::timeout(Duration::from_secs(3), channel.read_exact(&mut receipt)).await,
            Ok(Ok(_))
        ) && receipt == launch::READY
    }

    async fn relay(&mut self, leader: Pid) -> bool {
        let mut pending = Vec::new();
        let mut offset = 0;
        let mut delay = ACTIVE;
        while !self.close.stopped() {
            tokio::select! {
                frame = self.commands.recv(), if pending.is_empty() => match frame {
                    Some(Control::Write(bytes)) => { pending = bytes; offset = 0; }
                    Some(Control::Resize(rows, cols)) => {
                        let _ = launch::size_terminal(&self.master, (rows, cols));
                    }
                    None => break,
                },
                () = tokio::time::sleep(delay) => {},
            }
            if offset < pending.len() {
                match rustix::io::write(&self.master, &pending[offset..]) {
                    Ok(size) => offset += size,
                    Err(Errno::AGAIN | Errno::INTR) => {}
                    Err(_) => break,
                }
                if offset == pending.len() {
                    pending.clear();
                }
            }
            let active = self.drain();
            match rustix::process::waitid(
                WaitId::Pid(leader),
                WaitIdOptions::NOHANG | WaitIdOptions::EXITED | WaitIdOptions::NOWAIT,
            ) {
                Ok(None) | Err(Errno::INTR) => {}
                Ok(Some(_)) => return true,
                Err(_) => break,
            }
            delay = if active {
                ACTIVE
            } else {
                (delay * 2).min(IDLE)
            };
        }
        false
    }

    fn drain(&self) -> bool {
        let mut buffer = [0; 8192];
        let mut active = false;
        for _ in 0..8 {
            match rustix::io::read(&self.master, &mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(size) => {
                    self.output
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .append(&buffer[..size]);
                    active = true;
                }
            }
        }
        active
    }
}

async fn stop_group(leader: Pid) {
    // The direct child remains waitable, so its group number cannot be reassigned.
    let _ = rustix::process::kill_process_group(leader, Signal::HUP);
    tokio::time::sleep(Duration::from_millis(50)).await;
    let _ = rustix::process::kill_process_group(leader, Signal::KILL);
}
