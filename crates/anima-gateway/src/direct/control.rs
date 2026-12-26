//! The control stream of a direct session, as the relay's session (K4 Section 15.2).

use session_relay::control::{FromDevice, FromHub, HERE, LineError, Lines, write_here, write_line};
use session_relay::{Cause, ClientReport, GatewayLag, Session};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio::time::timeout;

/// A report that finds no room is left out: the next one says the same, newer.
const WAITING_LINES: usize = 16;

pub(super) struct Control<R> {
    from_hub: Lines<R>,
    to_hub: mpsc::Sender<FromDevice>,
}

impl<R: AsyncRead + Unpin> Control<R> {
    /// The task writes the lines, so a report never holds the relay. It is done when the last line has
    /// gone after the drop of the control stream.
    pub(super) fn new<W>(from_hub: Lines<R>, mut to: W) -> (Self, JoinHandle<()>)
    where
        W: AsyncWrite + Unpin + Send + 'static,
    {
        let (to_hub, mut lines) = mpsc::channel::<FromDevice>(WAITING_LINES);
        let written = tokio::spawn(async move {
            loop {
                let written = match timeout(HERE, lines.recv()).await {
                    Ok(Some(line)) => write_line(&mut to, &line).await,
                    Ok(None) => return,
                    Err(_) => write_here(&mut to).await,
                };
                if written.is_err() {
                    // The stream is gone both ways: the reading side ends the session.
                    return;
                }
            }
        });
        (Self { from_hub, to_hub }, written)
    }

    pub(super) async fn tell(&self, line: FromDevice) {
        // Refused only when the stream is gone, which `next` reports.
        let _ = self.to_hub.send(line).await;
    }

    /// The hub's next line. Cancel safe.
    ///
    /// # Errors
    /// The cause of the end: the hub is gone, or its line does not read.
    pub(super) async fn next(&mut self) -> Result<FromHub, Cause> {
        match self.from_hub.next().await {
            Ok(Some(line)) => Ok(line),
            Ok(None) | Err(LineError::Silent) => Err(Cause::HubShutdown),
            Err(_) => Err(Cause::GatewayError),
        }
    }

    /// The end that the hub asks for. Any other line is out of its order. Cancel safe.
    pub(super) async fn end(&mut self) -> Cause {
        match self.next().await {
            Ok(FromHub::End { cause }) | Err(cause) => cause,
            Ok(FromHub::Open(_) | FromHub::Refuse { .. }) => Cause::GatewayError,
        }
    }
}

impl<R: AsyncRead + Unpin + Send> Session for Control<R> {
    async fn ended(&mut self) -> Cause {
        self.end().await
    }

    fn hear_client(&self, report: ClientReport) {
        let _ = self.to_hub.try_send(FromDevice::Client(report));
    }

    fn hear_gateway(&self, lag: GatewayLag) {
        let _ = self.to_hub.try_send(FromDevice::Lag(lag));
    }
}
