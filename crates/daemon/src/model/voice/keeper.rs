//! The 15-second work of voice control: whether each model may run now, its load, and what the voice program reads
//! (`contracts/compute/voice-models.md`, Sections 3 to 5).

use std::time::Duration;

use chrono::Utc;
use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::names::Probe;
use daemon_core::model_work::voice::published::{Reason, State};
use daemon_core::model_work::voice::standing::Standing;
use daemon_core::model_work::voice::switch::Agreed;
use tokio::sync::watch;
use tokio::time::{Instant, MissedTickBehavior, interval};

mod pace;

use pace::Pace;

use super::policy::{Asked, Source};
use super::records::{self, Checked, Halt};
use super::{agreed, switch};
use crate::config::home::Home;
use crate::model::address::Jobs;
use crate::model::cycle::Node;
use crate::model::load::{self, measure::Measure, voice::Entry, voice::Named};
use crate::runtime::model_work::switch_on;

/// The time between two reads of the policy of the hub while voice models are on (Section 4).
const POLICY_EVERY: Duration = Duration::from_mins(5);

struct Keeper {
    node: Node,
    source: Source,
    home: Home,
    /// The load that passed each check.
    serving: Option<Agreed>,
    pace: Pace,
    /// The switch that `pace` belongs to.
    stamp: String,
    asked: Option<Instant>,
}

/// Looks at the switch, the limits and the copy each `every`, until `halted`. The servers end after it, with the daemon.
pub async fn keep(
    node: Node,
    source: Source,
    home: Home,
    (every, mut halted): (Duration, watch::Receiver<bool>),
) {
    let mut keeper = Keeper {
        node,
        source,
        home,
        serving: None,
        pace: Pace::default(),
        stamp: String::new(),
        asked: None,
    };
    let mut ticks = interval(every);
    ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        tokio::select! {
            _ = halted.changed() => return,
            () = async {
                ticks.tick().await;
                keeper.tick().await;
            } => {}
        }
    }
}

impl Keeper {
    fn policy(&self) -> Option<Standing> {
        let hub = (self.source.origin.as_str(), self.node.device);
        records::policy(&self.node.folders.state, hub)
    }

    /// The switch while it is on.
    fn set(&self) -> Option<switch::Set> {
        switch::read(self.home.dir())
            .unwrap_or_else(|error| {
                crate::report::voice_switch_unreadable(&error);
                None
            })
            .filter(|set| set.switch.on)
    }

    async fn tick(&mut self) {
        let Some(set) = self.set() else {
            self.end(State::Off, State::Off).await;
            self.node.loads.name_voice(None).await;
            return;
        };
        if self.stamp != set.stamp {
            // A person turned voice models on again, so nothing of before holds a load back.
            self.stamp.clone_from(&set.stamp);
            self.pace = Pace::default();
        }
        // The first load uses the kept policy and does not wait for the hub.
        if self.policy().is_none() {
            self.ask().await;
        }
        // TODO(VC9): the program `anima_speech` is not built, so no release of it is installed.
        let speech = set
            .switch
            .speech
            .as_ref()
            .map_or(State::Off, |_| State::Stopped(Reason::RuntimeMissing));
        match &set.switch.choice {
            None => {
                self.end(speech, State::Off).await;
                self.node.loads.name_voice(None).await;
            }
            Some(agreed) => {
                self.name(speech, agreed).await;
                self.choose(speech, agreed).await;
            }
        }
        if self.asked.is_none_or(|at| at.elapsed() >= POLICY_EVERY) {
            self.ask().await;
        }
    }

    /// Names the copy of the person; a different one of before goes first.
    async fn name(&mut self, speech: State, agreed: &Agreed) {
        let before = self.node.loads.named_voice().await;
        if before.is_some_and(|named| named.copy != agreed.copy) {
            self.end(speech, State::Loading).await;
        }
        let named = Named {
            copy: agreed.copy,
            stamp: self.stamp.clone(),
        };
        self.node.loads.name_voice(Some(named)).await;
    }

    /// Asks the hub for the policy. Only silence keeps the last answer: a refusal, a different hub or the end of the
    /// enrolment deletes it.
    async fn ask(&mut self) {
        self.asked = Some(Instant::now());
        let state = &self.node.folders.state;
        match (self.source.ask)().await {
            Asked::Limits(policy) => {
                records::keep_policy(state, (&self.source.origin, self.node.device), policy);
            }
            Asked::Ended => records::forget_policy(state),
            Asked::Silent => {}
        }
    }

    async fn publish(&self, speech: State, choice: State) {
        let serving = self
            .serving
            .as_ref()
            .filter(|_| choice == State::Ready)
            .map(|agreed| (self.node.device, agreed.copy));
        self.node
            .loads
            .publish_voice(&self.node.servers, Jobs { speech, choice }, serving)
            .await;
    }

    /// Publishes the end first, then unloads the copy after the request that runs.
    async fn end(&mut self, speech: State, choice: State) {
        self.publish(speech, choice).await;
        self.serving = None;
        if let Some(named) = self.node.loads.named_voice().await {
            let _step = self.node.loads.steps.lock().await;
            self.node
                .loads
                .end_voice(&self.node.servers, named.copy)
                .await;
        }
    }

    /// The memory share now, or why the choice model may not run.
    fn permitted(&self, agreed: &Agreed) -> Result<u8, Reason> {
        if !switch_on(&self.home) {
            return Err(Reason::SwitchOff);
        }
        let policy = self.policy().ok_or(Reason::PolicyUnknown)?;
        let share = policy.share(Utc::now())?;
        let state = &self.node.folders.state;
        let release = self.node.voice_release();
        if let Some(halt) = records::halt(state) {
            let same_runtime = halt.release.is_none() || halt.release == release;
            if halt.stamp == self.stamp && same_runtime {
                return Err(halt.reason);
            }
            records::end_halt(state);
        }
        if self.node.settings.sandbox {
            return Err(Reason::Isolation);
        }
        if agreed::seen(&self.node.folders.models, agreed.copy).is_err() {
            return Err(Reason::CopyMissing);
        }
        if release.is_none() {
            return Err(Reason::RuntimeMissing);
        }
        Ok(share)
    }

    async fn choose(&mut self, speech: State, agreed: &Agreed) {
        let share = match self.permitted(agreed) {
            Ok(share) => share,
            Err(reason) => return self.end(speech, State::Stopped(reason)).await,
        };
        let now = load::now();
        if self.serving.as_ref() == Some(agreed) {
            if self.node.loads.serves_voice(agreed.copy).await {
                return self.publish(speech, State::Ready).await;
            }
            self.serving = None;
            self.pace.lost(agreed.copy, now);
        }
        if now < self.pace.not_before {
            let reason = self.pace.waiting.unwrap_or(Reason::LoadFailed);
            return self.publish(speech, State::Stopped(reason)).await;
        }
        self.publish(speech, State::Loading).await;
        let state = match self.bring_up(agreed, share).await {
            Ok(()) => {
                self.serving = Some(agreed.clone());
                self.pace.loaded(load::now());
                State::Ready
            }
            Err(cause) => State::Stopped(self.failed(cause)),
        };
        self.publish(speech, state).await;
    }

    fn failed(&mut self, cause: Cause) -> Reason {
        crate::report::voice_model_failed(cause);
        let reason = Reason::from(cause);
        if reason.waits_for_a_person() || cause == Cause::LoadCrash {
            let halt = Halt {
                stamp: self.stamp.clone(),
                reason,
                release: self.node.voice_release(),
            };
            records::keep_halt(&self.node.folders.state, &halt);
        } else {
            self.pace.failed(cause, load::now());
        }
        reason
    }

    /// Loads the copy and checks it, before the voice program can read its address.
    async fn bring_up(&self, agreed: &Agreed, share: u8) -> Result<(), Cause> {
        let node = &self.node;
        let models = &node.folders.models;
        let seen = agreed::check(models, agreed).await?;
        let _step = node.loads.steps.lock().await;
        // An order of the hub can come before this step.
        if records::halt(&node.folders.state).is_some() {
            return Err(Cause::MemoryBusy);
        }
        let release = node.voice_router().await?;
        let entry = if self.pace.lost {
            Entry::Return
        } else {
            Entry::First
        };
        let target = (node.device, agreed.copy);
        node.loads
            .load_voice(&node.servers, target, (share, entry))
            .await?;
        let checked = Checked {
            release,
            agreed: agreed.clone(),
        };
        let passed = if agreed::seen(models, agreed.copy)? == seen {
            self.probe(&checked).await
        } else {
            Err(Cause::CopyChanged)
        };
        if passed.is_err() {
            node.loads.end_voice(&node.servers, agreed.copy).await;
        }
        passed
    }

    async fn probe(&self, checked: &Checked) -> Result<(), Cause> {
        let node = &self.node;
        if records::is_checked(&node.folders.state, checked) {
            return Ok(());
        }
        let ask = Measure {
            server: node.device,
            copy: checked.agreed.copy,
            probe: Probe::TextShort,
        };
        node.loads
            .measure(&node.servers, &node.launcher, ask)
            .await?;
        records::keep_checked(&node.folders.state, checked);
        Ok(())
    }
}
