//! A pair of directly supervised processes and their loopback ports.

use std::net::{Ipv4Addr, TcpListener};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt as _;
use tokio::net::TcpStream;
use tokio::process::Child;
use tokio::time::{Instant, sleep};

use super::{EmulatorError, Scope, Sdk, run_bytes, scoped_adb};
use crate::device_leases::android::rotation::{self, AndroidDisplayRotation};
use crate::device_leases::screenshot::MAX_BYTES;

const FIRST: u16 = 5586;
const LAST: u16 = 5682;
const BOOT_LIMIT: Duration = Duration::from_secs(180);
const WAIT: Duration = Duration::from_millis(250);

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in super::super) struct PortPair {
    console: u16,
    server: u16,
}

impl PortPair {
    pub(in super::super) fn valid(self) -> bool {
        (FIRST..=LAST).contains(&self.console)
            && self.console.is_multiple_of(2)
            && self.server >= 1024
            && self.server != 5037
            && !((FIRST..=LAST + 1).contains(&self.server))
    }

    pub(in super::super) fn are_free(self) -> bool {
        self.valid()
            && bind(self.console).is_ok()
            && bind(self.console + 1).is_ok()
            && bind(self.server).is_ok()
    }
}

pub(in super::super) struct Ports {
    pair: PortPair,
    console: TcpListener,
    transport: TcpListener,
    server: TcpListener,
}

impl Ports {
    pub(in super::super) fn allocate() -> Result<Self, EmulatorError> {
        let (port, console, transport) = (FIRST..=LAST)
            .step_by(2)
            .find_map(|port| Some((port, bind(port).ok()?, bind(port + 1).ok()?)))
            .ok_or(EmulatorError::Ownership)?;
        let server = bind(0).map_err(|_| EmulatorError::Ownership)?;
        let server_port = server
            .local_addr()
            .map_err(|_| EmulatorError::Ownership)?
            .port();
        let pair = PortPair {
            console: port,
            server: server_port,
        };
        if !pair.valid() {
            return Err(EmulatorError::Ownership);
        }
        Ok(Self {
            pair,
            console,
            transport,
            server,
        })
    }

    pub(in super::super) fn ports(&self) -> PortPair {
        self.pair
    }
}

fn bind(port: u16) -> std::io::Result<TcpListener> {
    TcpListener::bind((Ipv4Addr::LOCALHOST, port))
}

#[derive(Debug)]
pub(in super::super) struct EmulatorProcess {
    pair: PortPair,
    emulator: Child,
    server: Child,
}

impl EmulatorProcess {
    pub(in super::super) async fn stop(&mut self) -> Result<(), EmulatorError> {
        stop(&mut self.emulator).await?;
        stop(&mut self.server).await?;
        Ok(())
    }

    fn alive(&mut self) -> bool {
        self.emulator
            .try_wait()
            .is_ok_and(|status| status.is_none())
            && self.server.try_wait().is_ok_and(|status| status.is_none())
    }
}

async fn stop(process: &mut Child) -> Result<(), EmulatorError> {
    if process
        .try_wait()
        .map_err(|_| EmulatorError::Ownership)?
        .is_some()
    {
        return Ok(());
    }
    tokio::time::timeout(Duration::from_secs(10), process.kill())
        .await
        .map_err(|_| EmulatorError::Unconfirmed)?
        .map_err(|_| EmulatorError::Unconfirmed)
}

impl Sdk {
    pub(in super::super) async fn launch(
        &self,
        scope: &Scope,
        ports: Ports,
    ) -> Result<EmulatorProcess, EmulatorError> {
        let Ports {
            pair,
            console,
            transport,
            server,
        } = ports;
        let port = pair.server.to_string();
        let mut adb = self.command(scope, &self.adb);
        scoped_adb(&mut adb, pair.server);
        adb.args(["-P", &port, "nodaemon", "server"]);
        drop(server);
        let mut server = adb.spawn().map_err(|_| EmulatorError::Tool)?;
        let until = Instant::now() + BOOT_LIMIT;
        wait_for_server(&mut server, pair).await?;
        let address = format!("{},{}", pair.console, pair.console + 1);
        let mut emulator = self.command(scope, &self.emulator);
        scoped_adb(&mut emulator, pair.server);
        emulator.args([
            "-avd",
            &scope.name,
            "-ports",
            &address,
            "-no-window",
            "-no-snapshot",
            "-no-audio",
            "-no-boot-anim",
            "-camera-back",
            "none",
            "-camera-front",
            "none",
        ]);
        drop((console, transport));
        let emulator = emulator.spawn().map_err(|_| EmulatorError::Tool)?;
        let mut owned = EmulatorProcess {
            pair,
            emulator,
            server,
        };
        loop {
            match self.confirm_ready(scope, &mut owned).await {
                Ok(()) => return Ok(owned),
                Err(EmulatorError::Ownership) => break,
                Err(_) if Instant::now() >= until => break,
                Err(_) => sleep(WAIT).await,
            }
        }
        owned.stop().await?;
        Err(EmulatorError::BootFailed)
    }

    pub(in super::super) async fn capture(
        &self,
        scope: &Scope,
        owned: &mut EmulatorProcess,
    ) -> Result<Vec<u8>, EmulatorError> {
        self.confirm_ready(scope, owned).await?;
        let bytes = self
            .read_owned::<MAX_BYTES>(
                scope,
                owned.pair,
                &["exec-out", "screencap", "-p"],
                Duration::from_secs(5),
            )
            .await?;
        self.confirm_ready(scope, owned).await?;
        Ok(bytes)
    }

    pub(in super::super) async fn capture_video(
        &self,
        scope: &Scope,
        owned: &mut EmulatorProcess,
    ) -> Result<(Vec<u8>, Option<AndroidDisplayRotation>), EmulatorError> {
        const LIMIT: usize = daemon_core::device_screen::avcc::MAX_MESSAGE_BYTES;
        self.confirm_ready(scope, owned).await?;
        let before = self.display_rotation(scope, owned.pair).await;
        let bytes = self
            .read_owned::<LIMIT>(
                scope,
                owned.pair,
                &[
                    "exec-out",
                    "screenrecord",
                    "--output-format=h264",
                    "--time-limit",
                    "1",
                    "--bit-rate",
                    "2000000",
                    "-",
                ],
                Duration::from_secs(5),
            )
            .await?;
        let after = self.display_rotation(scope, owned.pair).await;
        self.confirm_ready(scope, owned).await?;
        Ok((bytes, rotation::agree(before, after)?))
    }

    async fn display_rotation(
        &self,
        scope: &Scope,
        pair: PortPair,
    ) -> Option<AndroidDisplayRotation> {
        let info = self
            .read_owned::<{ rotation::LIMIT }>(
                scope,
                pair,
                &["shell", "cmd", "display", "get-displays"],
                Duration::from_millis(500),
            )
            .await
            .ok()?;
        rotation::primary(&info)
    }

    async fn read_owned<const LIMIT: usize>(
        &self,
        scope: &Scope,
        pair: PortPair,
        args: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, EmulatorError> {
        let port = pair.server.to_string();
        let serial = format!("emulator-{}", pair.console);
        let mut command = self.command(scope, &self.adb);
        scoped_adb(&mut command, pair.server);
        command.args(["-P", &port, "-s", &serial]);
        command.args(args);
        run_bytes::<LIMIT>(&mut command, limit, None).await
    }

    pub(in super::super) async fn confirm_ready(
        &self,
        scope: &Scope,
        owned: &mut EmulatorProcess,
    ) -> Result<(), EmulatorError> {
        if !owned.alive() {
            return Err(EmulatorError::Ownership);
        }
        let port = owned.pair.server.to_string();
        let serial = format!("emulator-{}", owned.pair.console);
        let options = ["-P", port.as_str(), "-s", serial.as_str()];
        let command = [&options[..], &["emu", "avd", "name"]].concat();
        let named = match self.run_adb(scope, &command, owned.pair.server).await {
            Ok(named) => named,
            Err(error) => {
                register(owned.pair).await;
                return Err(error);
            }
        };
        if named
            .lines()
            .next()
            .is_none_or(|name| name.trim() != scope.name)
        {
            return Err(EmulatorError::Ownership);
        }
        let command = [&options[..], &["shell", "getprop", "sys.boot_completed"]].concat();
        let booted = self.run_adb(scope, &command, owned.pair.server).await?;
        if booted.trim() != "1" {
            return Err(EmulatorError::BootFailed);
        }
        Ok(())
    }
}

async fn wait_for_server(server: &mut Child, pair: PortPair) -> Result<(), EmulatorError> {
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        if server
            .try_wait()
            .map_err(|_| EmulatorError::Tool)?
            .is_some()
        {
            return Err(EmulatorError::Ownership);
        }
        if bind(pair.server).is_err() {
            return Ok(());
        }
        if Instant::now() >= until {
            return Err(EmulatorError::Tool);
        }
        sleep(WAIT).await;
    }
}

// The scanner stays disabled. Reannounce only the owned emulator's local transport.
async fn register(pair: PortPair) {
    if bind(pair.console + 1).is_ok() {
        return;
    }
    let _ = tokio::time::timeout(Duration::from_secs(1), async {
        let mut socket = TcpStream::connect((Ipv4Addr::LOCALHOST, pair.server)).await?;
        let request = format!("host:emulator:{}", pair.console + 1);
        let frame = format!("{:04x}{request}", request.len());
        socket.write_all(frame.as_bytes()).await
    })
    .await;
}
