//! The load of one voice model with its checks, before the voice program can read its address.

use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::files::SPEECH_FILES;
use daemon_core::model_work::names::Probe;
use daemon_core::model_work::voice::Job;
use daemon_core::model_work::voice::switch::Agreed;

use super::Keeper;
use crate::model::cycle::voice_name;
use crate::model::load::{measure::Measure, voice::Entry};
use crate::model::voice::agreed;
use crate::model::voice::records::{self, Checked};

impl Keeper {
    /// The release that would run the model now; `None` when none is installed.
    pub(super) fn release(&self, job: Job) -> Option<String> {
        match job {
            Job::Speech => self.node.speech_release().as_ref().map(voice_name),
            Job::Choice => self.node.voice_release(),
        }
    }

    pub(super) async fn serves(&self, job: Job, agreed: &Agreed) -> bool {
        let (loads, copy) = (&self.node.loads, agreed.copy);
        match job {
            Job::Speech => loads.serves_speech(&self.node.servers, copy).await,
            Job::Choice => loads.serves_voice(copy).await,
        }
    }

    /// Unloads the copy after the request that runs.
    pub(super) async fn unload(&self, job: Job) {
        let loads = &self.node.loads;
        let Some(named) = loads.named_voice(job).await else {
            return;
        };
        let _step = loads.steps.lock().await;
        match job {
            Job::Speech => loads.end_speech(named.copy).await,
            Job::Choice => {
                loads.end_voice(&self.node.servers, named.copy).await;
            }
        }
    }

    pub(super) async fn bring_up(&self, job: Job, agreed: &Agreed, share: u8) -> Result<(), Cause> {
        let models = &self.node.folders.models;
        let seen = agreed::check(models, agreed).await?;
        let _step = self.node.loads.steps.lock().await;
        // An order of the hub can come before this step.
        if records::halt(&self.node.folders.state, job).is_some() {
            return Err(Cause::MemoryBusy);
        }
        let entry = if self.track(job).pace.lost {
            Entry::Return
        } else {
            Entry::First
        };
        let release = match job {
            Job::Speech => self.start_speech(agreed, (share, entry)).await?,
            Job::Choice => self.load_choice(agreed, (share, entry)).await?,
        };
        let checked = Checked {
            release,
            agreed: agreed.clone(),
        };
        let passed = if agreed::seen(models, agreed.copy)? == seen {
            self.probe(job, &checked).await
        } else {
            Err(Cause::CopyChanged)
        };
        if passed.is_err() {
            let loads = &self.node.loads;
            match job {
                Job::Speech => loads.end_speech(agreed.copy).await,
                Job::Choice => {
                    loads.end_voice(&self.node.servers, agreed.copy).await;
                }
            }
        }
        passed
    }

    async fn load_choice(&self, agreed: &Agreed, how: (u8, Entry)) -> Result<String, Cause> {
        let node = &self.node;
        let release = node.voice_router().await?;
        let target = (node.device, agreed.copy);
        node.loads.load_voice(&node.servers, target, how).await?;
        Ok(release)
    }

    async fn start_speech(
        &self,
        agreed: &Agreed,
        (share, entry): (u8, Entry),
    ) -> Result<String, Cause> {
        let node = &self.node;
        if !agreed
            .files
            .iter()
            .map(|file| file.name.as_str())
            .eq(SPEECH_FILES)
        {
            return Err(Cause::FileRejected);
        }
        let release = node.speech_release().ok_or(Cause::RuntimeNotInstalled)?;
        let start = node.start_speech(agreed.copy, &release);
        node.loads
            .load_speech(&node.servers, (agreed.copy, share, entry), start)
            .await?;
        Ok(voice_name(&release))
    }

    async fn probe(&self, job: Job, checked: &Checked) -> Result<(), Cause> {
        let (node, copy) = (&self.node, checked.agreed.copy);
        if records::is_checked(&node.folders.state, job, checked) {
            return Ok(());
        }
        match job {
            Job::Speech => {
                node.loads
                    .probe_speech(&node.servers, &node.launcher, copy)
                    .await?;
            }
            Job::Choice => {
                let ask = Measure {
                    server: node.device,
                    copy,
                    probe: Probe::TextShort,
                };
                node.loads
                    .measure(&node.servers, &node.launcher, ask)
                    .await?;
            }
        }
        records::keep_checked(&node.folders.state, job, checked);
        Ok(())
    }
}
