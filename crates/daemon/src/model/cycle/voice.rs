//! The managed router for voice control: started from an installed release only, because the hub orders each
//! download (`contracts/compute/voice-models.md`, Section 3).

use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::names::Word as _;
use daemon_core::model_work::releases::Release;
use daemon_core::model_work::settings::ServerSettings;

use super::{Node, install};

/// The name of a release in the records of voice control.
#[must_use]
pub fn name(release: &Release) -> String {
    format!(
        "{} {} {}",
        release.runtime.as_str(),
        release.version,
        release.backend.as_str()
    )
}

impl Node {
    fn ready_releases(&self) -> Vec<Release> {
        let mut releases = self.candidates();
        releases.retain(|release| {
            self.sources
                .find(release, self.os.as_str(), self.architecture.as_str())
                .is_ok_and(|entry| install::installed(&self.folders, release, entry))
        });
        releases
    }

    /// The release that voice control would start now; `None` when none is installed.
    pub(in crate::model) fn voice_release(&self) -> Option<String> {
        self.ready_releases().first().map(name)
    }

    /// The release of the managed router, which this starts when it does not run.
    ///
    /// # Errors
    /// `isolation_failed` with the sandbox on; `runtime_not_installed`; the causes of a `server_start`.
    pub(in crate::model) async fn voice_router(&self) -> Result<String, Cause> {
        if self.settings.sandbox {
            return Err(Cause::IsolationFailed);
        }
        let (running, tried) = self.current_router(&self.device).await?;
        if let Some(release) = running {
            return Ok(name(&release));
        }
        let mut releases = self.ready_releases();
        // A release that failed goes last, and is tried again only when no other one starts.
        releases.sort_by_key(|release| tried.contains(release));
        let mut failed = Cause::RuntimeNotInstalled;
        for release in releases {
            match self
                .start(self.device, &release, &ServerSettings::default())
                .await
            {
                Ok(()) => {
                    self.servers.lock().await.automatic = Some(self.device);
                    return Ok(name(&release));
                }
                Err(cause) => failed = cause,
            }
        }
        Err(failed)
    }
}
