//! Bounded display observations over the owned emulator's ADB transport.

use std::time::Duration;

use super::{EmulatorProcess, PortPair};
use crate::device_leases::android::{
    rotation::{self, AndroidDisplayRotation},
    sdk::{EmulatorError, Scope, Sdk, run_bytes, scoped_adb},
};
use crate::device_leases::screenshot::MAX_BYTES;

enum Probe {
    Screenshot,
    Video,
    Rotation,
}

impl Probe {
    const fn request(self) -> (&'static [&'static str], Duration) {
        match self {
            Self::Screenshot => (&["exec-out", "screencap", "-p"], Duration::from_secs(5)),
            Self::Video => (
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
            ),
            Self::Rotation => (
                &["shell", "cmd", "display", "get-displays"],
                Duration::from_millis(500),
            ),
        }
    }
}

impl Sdk {
    pub(in crate::device_leases::android) async fn capture(
        &self,
        scope: &Scope,
        owned: &mut EmulatorProcess,
    ) -> Result<Vec<u8>, EmulatorError> {
        self.confirm_ready(scope, owned).await?;
        let bytes = self
            .read_owned::<MAX_BYTES>(scope, owned.pair, Probe::Screenshot)
            .await?;
        self.confirm_ready(scope, owned).await?;
        Ok(bytes)
    }

    pub(in crate::device_leases::android) async fn capture_video(
        &self,
        scope: &Scope,
        owned: &mut EmulatorProcess,
    ) -> Result<(Vec<u8>, Option<AndroidDisplayRotation>), EmulatorError> {
        const LIMIT: usize = daemon_core::device_screen::avcc::MAX_MESSAGE_BYTES;
        self.confirm_ready(scope, owned).await?;
        let before = self.display_rotation(scope, owned.pair).await;
        let bytes = self
            .read_owned::<LIMIT>(scope, owned.pair, Probe::Video)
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
            .read_owned::<{ rotation::LIMIT }>(scope, pair, Probe::Rotation)
            .await
            .ok()?;
        rotation::primary(&info)
    }

    async fn read_owned<const LIMIT: usize>(
        &self,
        scope: &Scope,
        pair: PortPair,
        probe: Probe,
    ) -> Result<Vec<u8>, EmulatorError> {
        let (args, limit) = probe.request();
        let port = pair.server.to_string();
        let serial = format!("emulator-{}", pair.console);
        let mut command = self.command(scope, &self.adb);
        scoped_adb(&mut command, pair.server);
        command.args(["-P", &port, "-s", &serial]);
        command.args(args);
        run_bytes::<LIMIT>(&mut command, limit, None).await
    }
}
