//! K4 Section 9: the device's transfer flags, and for an upload its operating system, are read
//! again at each request.

use std::sync::Arc;

use axum::{body::Bytes, extract::ws::Message};
use sqlx::PgPool;
use tokio::time::Instant;

use super::{
    device::{Asked, Broken, Handle, Remote},
    protocol::{self, DevicePath, Refusal, Request},
    relay::{Active, Done, Relay, Stage},
    transfer::{Direction, Outcome, Transfer},
    windows_names,
};
use crate::{
    fleet::{
        devices::{self, Device, OperatingSystem},
        sessions::end::{Cause, unreadable},
    },
    ids::DeviceId,
};

/// The device as it is now; `None` when it was removed.
async fn current(db: &PgPool, device: DeviceId) -> Result<Option<Device>, Broken> {
    match devices::get(db, device).await {
        Ok(device) => Ok(Some(device)),
        Err(devices::Error::NotFound(_)) => Ok(None),
        Err(_) => Err(Broken::Devices),
    }
}

async fn readable(db: PgPool, device: DeviceId, remote: Arc<Remote>, path: DevicePath) -> Done {
    let open: Asked<(Handle, u64)> = match current(&db, device).await {
        Ok(Some(device)) if device.transfer.download => remote.open_download(&path).await,
        Ok(Some(_)) => Ok(Err(Refusal::DownloadOff)),
        Ok(None) => Ok(Err(Refusal::Denied)),
        Err(broken) => Err(broken),
    };
    Done::Readable(open)
}

/// The transfer flag is checked before the name: with uploads off, every upload is `UPLOAD_OFF`.
async fn created(db: PgPool, device: DeviceId, remote: Arc<Remote>, path: DevicePath) -> Done {
    let create: Asked<Handle> = match current(&db, device).await {
        Ok(Some(device)) if !device.transfer.upload => Ok(Err(Refusal::UploadOff)),
        Ok(Some(device))
            if device.os == OperatingSystem::Windows && windows_names::refuses(path.as_str()) =>
        {
            Ok(Err(Refusal::NameNotAllowed))
        }
        Ok(Some(_)) => remote.create(&path).await,
        Ok(None) => Ok(Err(Refusal::Denied)),
        Err(broken) => Err(broken),
    };
    Done::Created(create)
}

impl Relay {
    pub(super) fn on_client(
        &mut self,
        message: Option<Result<Message, axum::Error>>,
    ) -> Result<(), Cause> {
        self.client_quiet.restart(Instant::now());
        match message {
            Some(Ok(Message::Binary(bytes))) => self.on_frame(bytes),
            Some(Ok(Message::Text(text))) => match protocol::parse(&text) {
                Ok(request) => self.on_request(request),
                Err(_) => Err(Cause::InvalidInstruction),
            },
            Some(Ok(Message::Ping(_) | Message::Pong(_))) => Ok(()),
            Some(Ok(Message::Close(_))) | None => Err(Cause::OperatorClosed),
            Some(Err(error)) => Err(unreadable(error)),
        }
    }

    fn on_frame(&mut self, bytes: Bytes) -> Result<(), Cause> {
        let Some(Active { transfer, stage }) = self.active.as_mut() else {
            return Err(Cause::InvalidInstruction);
        };
        if transfer.direction != Direction::Upload {
            return Err(Cause::InvalidInstruction);
        }
        let offset = transfer
            .take(bytes.len())
            .map_err(|_| Cause::InvalidInstruction)?;
        let complete = transfer.is_complete();
        match stage {
            Stage::Discarding if complete => self.active = None,
            Stage::Open(handle) if !bytes.is_empty() => {
                let (remote, handle) = (Arc::clone(&self.remote), handle.clone());
                self.start(async move {
                    Done::Wrote(remote.write(&handle, offset, bytes.to_vec()).await)
                });
            }
            Stage::Discarding | Stage::Open(_) => {}
            Stage::Opening | Stage::Closing(_) => return Err(Cause::InvalidInstruction),
        }
        Ok(())
    }

    fn on_request(&mut self, request: Request) -> Result<(), Cause> {
        let (db, device) = (self.trail.db.clone(), self.trail.ticket.device);
        let remote = Arc::clone(&self.remote);
        match (request, self.active.is_some()) {
            (Request::Ping, _) | (Request::Cancel, false) => {}
            (Request::Cancel, true) => self.cancel(),
            (_, true) => return Err(Cause::InvalidInstruction),
            (Request::List(path), false) => {
                let cap = self.max_entries;
                self.start(async move { Done::Listed(remote.list(&path, cap).await) });
            }
            (Request::Download(path), false) => {
                self.begin(Transfer::new(Direction::Download, path.clone(), 0));
                self.start(readable(db, device, remote, path));
            }
            (Request::Upload { path, size }, false) => {
                self.begin(Transfer::new(Direction::Upload, path.clone(), size));
                self.start(created(db, device, remote, path));
            }
        }
        Ok(())
    }

    fn begin(&mut self, transfer: Transfer) {
        self.active = Some(Active {
            transfer,
            stage: Stage::Opening,
        });
    }

    fn cancel(&mut self) {
        let Some(active) = self.active.as_mut() else {
            return;
        };
        match &active.stage {
            Stage::Open(handle) => {
                let handle = handle.clone();
                let upload = active.transfer.direction == Direction::Upload;
                let path = active.transfer.path.clone();
                active.stage = Stage::Closing(Outcome::Cancelled);
                let remote = Arc::clone(&self.remote);
                self.start(async move {
                    let closed = remote.close(&handle).await;
                    if upload {
                        return Done::Closed(remote.remove(&path).await);
                    }
                    Done::Closed(closed)
                });
            }
            Stage::Discarding => self.active = None,
            Stage::Opening | Stage::Closing(_) => {}
        }
    }

    /// The time a device answer took is not the client's silence.
    pub(super) async fn on_done(&mut self, done: Done) -> Result<(), Cause> {
        self.work = None;
        self.device_quiet.restart(Instant::now());
        self.client_quiet.restart(Instant::now());
        match done {
            Done::Listed(Ok(Ok(listing))) => self.send_owned(protocol::entries(&listing)).await,
            Done::Listed(Ok(Err(refused))) => self.send_owned(protocol::refused(refused)).await,
            Done::Readable(Ok(Ok((handle, size)))) => self.opened(handle, Some(size)).await,
            Done::Created(Ok(Ok(handle))) => self.opened(handle, None).await,
            Done::Readable(Ok(Err(refused))) | Done::Created(Ok(Err(refused))) => {
                self.refused(refused).await
            }
            Done::Read(Ok(data), asked) => self.read(data, asked).await,
            Done::Wrote(Ok(())) => {
                self.close_if_complete();
                Ok(())
            }
            Done::Closed(closed) => self.closed(closed).await,
            Done::Alive(Ok(())) => Ok(()),
            Done::Listed(Err(broken))
            | Done::Readable(Err(broken))
            | Done::Created(Err(broken))
            | Done::Read(Err(broken), _)
            | Done::Wrote(Err(broken))
            | Done::Alive(Err(broken)) => Err(self.broken(broken)),
        }
    }

    async fn send_owned(&mut self, text: String) -> Result<(), Cause> {
        self.send(Message::Text(text.into())).await
    }

    async fn opened(&mut self, handle: Handle, size: Option<u64>) -> Result<(), Cause> {
        let Some(active) = self.active.as_mut() else {
            return Err(Cause::GatewayError);
        };
        active.stage = Stage::Open(handle);
        if let Some(size) = size {
            active.transfer.size = size;
            self.send_owned(protocol::download(size)).await?;
            if size > 0 {
                self.read_next();
                return Ok(());
            }
        }
        self.close_if_complete();
        Ok(())
    }

    async fn refused(&mut self, reason: Refusal) -> Result<(), Cause> {
        let Some(active) = self.active.take() else {
            return Err(Cause::GatewayError);
        };
        if !self
            .audit(&active.transfer, Outcome::Refused, Some(reason))
            .await
        {
            return Err(Cause::GatewayError);
        }
        self.send_owned(protocol::refused(reason)).await?;
        let transfer = active.transfer;
        if transfer.direction == Direction::Upload && transfer.size > 0 {
            self.active = Some(Active {
                transfer,
                stage: Stage::Discarding,
            });
        }
        Ok(())
    }

    async fn read(&mut self, data: Vec<u8>, asked: u32) -> Result<(), Cause> {
        let Some(active) = self.active.as_mut() else {
            return Err(Cause::GatewayError);
        };
        if active.transfer.add_read(data.len(), asked).is_err() {
            return Err(self.broken(Broken::Sftp));
        }
        self.send(Message::Binary(data.into())).await?;
        if !self.close_if_complete() {
            self.read_next();
        }
        Ok(())
    }

    fn read_next(&mut self) {
        let Some(Active {
            transfer,
            stage: Stage::Open(handle),
        }) = &self.active
        else {
            return;
        };
        let (asked, offset) = (transfer.next_read(), transfer.moved);
        let (remote, handle) = (Arc::clone(&self.remote), handle.clone());
        self.start(async move { Done::Read(remote.read(&handle, offset, asked).await, asked) });
    }

    /// `true` when it started the close.
    fn close_if_complete(&mut self) -> bool {
        let Some(active) = self.active.as_mut() else {
            return false;
        };
        let Stage::Open(handle) = &active.stage else {
            return false;
        };
        if !active.transfer.is_complete() {
            return false;
        }
        let (remote, handle) = (Arc::clone(&self.remote), handle.clone());
        active.stage = Stage::Closing(Outcome::Done);
        self.start(async move { Done::Closed(remote.close(&handle).await) });
        true
    }

    /// Only a finished upload fails on a bad close: a download's bytes are all sent, and a
    /// cancelled transfer is over either way.
    async fn closed(&mut self, closed: Result<(), Broken>) -> Result<(), Cause> {
        let Some(Active {
            transfer,
            stage: Stage::Closing(outcome),
        }) = self.active.take()
        else {
            return Err(Cause::GatewayError);
        };
        if let Err(broken) = closed
            && transfer.direction == Direction::Upload
            && outcome == Outcome::Done
        {
            self.active = Some(Active {
                transfer,
                stage: Stage::Closing(outcome),
            });
            return Err(self.broken(broken));
        }
        if !self.audit(&transfer, outcome, None).await {
            return Err(Cause::GatewayError);
        }
        self.send_text(protocol::DONE).await
    }
}
