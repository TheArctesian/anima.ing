//! The server `anima_speech` of the speech copy (`contracts/compute/voice-models.md`, Section 7): one copy, a server of
//! its own, and only from an installed release.

use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::command;
use daemon_core::model_work::names::{Backend, Runtime, Word as _};
use daemon_core::model_work::releases::{self, Release};
use uuid::Uuid;

use super::{Node, install};
use crate::model::supervise::Servers;

impl Node {
    /// The newest installed release for speech.
    pub(in crate::model) fn speech_release(&self) -> Option<Release> {
        let (os, architecture) = (self.os.as_str(), self.architecture.as_str());
        self.sources
            .sources
            .iter()
            .filter(|entry| entry.runtime == Runtime::AnimaSpeech.as_str())
            .filter_map(|entry| {
                let release = Release {
                    runtime: Runtime::AnimaSpeech,
                    version: entry.version.clone(),
                    backend: Backend::parse(&entry.backend)?,
                };
                releases::accepted(&release).ok()?;
                let entry = self.sources.find(&release, os, architecture).ok()?;
                install::installed(&self.folders, &release, entry).then_some(release)
            })
            .max_by_key(|release| Release::number(release.runtime, &release.version))
    }

    /// Starts the server of `copy`; the copy gives the server its identifier. It listens after the model loaded.
    ///
    /// # Errors
    /// The causes of a `server_start`.
    pub(in crate::model) async fn start_speech(
        &self,
        copy: Uuid,
        release: &Release,
    ) -> Result<(), Cause> {
        crate::model::folders::make_all(&self.folders).map_err(|_| Cause::LimitDisk)?;
        let folder = self.folders.models.join("copies").join(copy.to_string());
        let server = self.server_for(copy, release, move |port| {
            command::speech_arguments(port, &folder)
        })?;
        self.servers.lock().await.stop(copy).await;
        let place = self.folders.server(copy);
        let relative = place
            .strip_prefix(&self.folders.state)
            .map_err(|_| Cause::LimitDisk)?;
        crate::model::folders::private_below(&self.folders.state, relative)
            .map_err(|_| Cause::LimitDisk)?;
        let clock = self.started;
        let ready = Servers::ready(server, move || clock.elapsed().as_secs()).await?;
        self.servers.lock().await.ready_server(copy, ready);
        Ok(())
    }
}
