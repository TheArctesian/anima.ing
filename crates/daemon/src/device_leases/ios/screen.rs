//! A still image from one ready simulator in the existing private lease set.

use std::io::Read as _;
use std::path::Path;
use std::time::Duration;

use tokio::time::Instant;

use super::{LeaseGeneration, SimulatorError, SimulatorLeases, SimulatorScreenshot, State};
use crate::device_leases::screenshot;

impl SimulatorLeases {
    /// Captures one image for a trusted node-local caller holding live screenshot authority.
    /// The caller checks its viewing permission and the sign-in placeholder before requesting it.
    /// # Errors
    /// Refuses a stale generation, ended lease, expired permit, or unverified image.
    pub async fn capture_screenshot(
        &mut self,
        lease: LeaseGeneration,
        authority_until: Instant,
    ) -> Result<SimulatorScreenshot, SimulatorError> {
        let deadline = screenshot::deadline(authority_until).ok_or(SimulatorError::Ended)?;
        let entry = self.store.reclaim_entry(lease)?;
        let State::Ready { device } = entry.state else {
            return Err(SimulatorError::Ended);
        };
        tokio::time::timeout_at(deadline, async {
            self.tool.require_booted(&entry, device).await?;
            // simctl treats `-` as a literal filename. Keep its output in a private directory.
            let output = tempfile::tempdir_in(self.tool.device_set())
                .map_err(|_| SimulatorError::Storage)?;
            let path = output.path().join("screen.png");
            let filename = path.to_str().ok_or(SimulatorError::Storage)?;
            self.tool
                .run(
                    [
                        "io",
                        &device.to_string(),
                        "screenshot",
                        "--type=png",
                        filename,
                    ],
                    Duration::from_secs(5),
                )
                .await?;
            let image = tokio::task::spawn_blocking(move || {
                let _output = output;
                read_image(&path)
            })
            .await
            .map_err(|_| SimulatorError::Tool)?
            .ok_or(SimulatorError::InvalidResponse)?;
            self.tool.require_booted(&entry, device).await?;
            if Instant::now() >= deadline {
                return Err(SimulatorError::Unconfirmed);
            }
            Ok(image)
        })
        .await
        .map_err(|_| SimulatorError::Unconfirmed)?
    }
}

fn read_image(path: &Path) -> Option<SimulatorScreenshot> {
    let metadata = path.symlink_metadata().ok()?;
    if !metadata.is_file() || metadata.len() > screenshot::MAX_BYTES as u64 {
        return None;
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take((screenshot::MAX_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .ok()?;
    screenshot::decode(bytes)
}
